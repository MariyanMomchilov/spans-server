use std::{
    cell::RefCell,
    collections::HashSet,
    rc::{Rc, Weak},
};

struct SpanLog<'a> {
    trace_id: &'a str,
    span_id: &'a str,
    parent_id: Option<&'a str>,
}

#[derive(Debug)]
struct SpanNode<'a> {
    trace_id: &'a str,
    id: &'a str,
    parent: Option<Weak<RefCell<SpanNode<'a>>>>,
    children: Vec<Rc<RefCell<SpanNode<'a>>>>,
}

impl<'a> SpanNode<'a> {
    fn from_log(log: &'a SpanLog) -> Self {
        SpanNode {
            trace_id: log.trace_id,
            id: log.span_id,
            parent: None,
            children: Vec::new(),
        }
    }
}

impl<'a> Drop for SpanNode<'a> {
    fn drop(&mut self) {
        let mut all_spans = Vec::new();

        for ch in self.children.iter() {
            all_spans.push(Rc::clone(ch));
        }

        let mut crr = 0;
        while crr < all_spans.len() {
            let crr_span = Rc::clone(&all_spans[crr]);
            let crr_br = crr_span.borrow();
            let crr_chs = &crr_br.children;
            for ch in crr_chs {
                all_spans.push(Rc::clone(ch));
            }
            crr += 1;
        }

        for span in all_spans.into_iter().rev() {
            span.borrow_mut().children.clear();
        }
    }
}

fn find_children<'a>(
    parent_span_id: &'a str,
    span_logs: &'a Vec<SpanLog<'a>>,
) -> Vec<&'a SpanLog<'a>> {
    span_logs
        .iter()
        .filter(|l| l.parent_id.map_or(false, |p| p == parent_span_id))
        .collect()
}

fn build_tree_stack<'a>(span_logs: &'a Vec<SpanLog<'a>>) -> Rc<RefCell<SpanNode<'a>>> {
    let root_span = find_root_span_log(&span_logs);
    if root_span.is_none() {
        // replace with error
        panic!("Missing root span");
    }

    let root_span = root_span.unwrap();

    let root_span_node = Rc::new(RefCell::new(SpanNode::from_log(root_span)));

    let mut span_stack: Vec<Rc<RefCell<SpanNode<'a>>>> = Vec::new();
    span_stack.push(Rc::clone(&root_span_node));

    while !span_stack.is_empty() {
        let top = span_stack.pop().unwrap();

        // Set parent's child
        if let Some(p) = &top.borrow().parent {
            if let Some(p_rc) = p.upgrade() {
                p_rc.borrow_mut().children.push(Rc::clone(&top));
            }
        }

        let children = find_children(top.borrow().id, span_logs);

        // For cyclic dependency add check here
        for ch in children.into_iter().rev() {
            let mut node = SpanNode::from_log(ch);
            node.parent = Some(Rc::downgrade(&top));
            let node_rc_ref = Rc::new(RefCell::new(node));
            span_stack.push(node_rc_ref);
        }
    }

    root_span_node
}

fn build_tree<'a>(span_logs: &'a Vec<SpanLog<'a>>) -> Rc<RefCell<SpanNode<'a>>> {
    let root_span = find_root_span_log(&span_logs);
    if root_span.is_none() {
        // replace with error
        panic!("Missing root span");
    }

    let root_span = root_span.unwrap();

    create_span_node(root_span, &span_logs, None)
}

fn create_span_node<'a>(
    span_log: &'a SpanLog,
    span_logs: &'a Vec<SpanLog<'a>>,
    parent: Option<Weak<RefCell<SpanNode<'a>>>>,
) -> Rc<RefCell<SpanNode<'a>>> {
    let span_node = Rc::new(RefCell::new(SpanNode {
        trace_id: span_log.trace_id,
        id: span_log.span_id,
        children: Vec::new(),
        parent,
    }));

    let span_log_children = span_logs.iter().filter(|l| {
        if let Some(parent_span_id) = &l.parent_id {
            if *parent_span_id == span_log.span_id {
                return true;
            }
        }
        false
    });

    for span_child_log in span_log_children {
        let span_child_node =
            create_span_node(span_child_log, span_logs, Some(Rc::downgrade(&span_node)));
        span_node.borrow_mut().children.push(span_child_node);
    }

    span_node
}

fn find_root_span_log<'a>(span_logs: &'a Vec<SpanLog<'a>>) -> Option<&'a SpanLog<'a>> {
    span_logs.iter().find(|log| log.parent_id.is_none())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let spans = vec![
            SpanLog {
                trace_id: "trace-id",
                span_id: "span-id-1",
                parent_id: None,
            },
            SpanLog {
                trace_id: "trace-id",
                span_id: "span-id-3",
                parent_id: Some("span-id-1"),
            },
            SpanLog {
                trace_id: "trace-id",
                span_id: "span-id-4",
                parent_id: Some("span-id-2"),
            },
            SpanLog {
                trace_id: "trace-id",
                span_id: "span-id-2",
                parent_id: Some("span-id-1"),
            },
        ];
        let span_tree = build_tree(&spans);
        assert_eq!(span_tree.borrow().id, "span-id-1");
        assert_eq!(span_tree.borrow().children.len(), 2);
        assert_eq!(
            span_tree.borrow().children[1].borrow().id,
            String::from("span-id-2")
        );
        assert_eq!(
            span_tree.borrow().children[0].borrow().id,
            String::from("span-id-3")
        );
    }

    #[test]
    fn it_works_stack() {
        let spans = vec![
            SpanLog {
                trace_id: "trace-id",
                span_id: "span-id-1",
                parent_id: None,
            },
            SpanLog {
                trace_id: "trace-id",
                span_id: "span-id-3",
                parent_id: Some("span-id-1"),
            },
            SpanLog {
                trace_id: "trace-id",
                span_id: "span-id-4",
                parent_id: Some("span-id-2"),
            },
            SpanLog {
                trace_id: "trace-id",
                span_id: "span-id-2",
                parent_id: Some("span-id-1"),
            },
        ];
        let span_tree = build_tree_stack(&spans);
        assert_eq!(span_tree.borrow().id, "span-id-1");
        assert_eq!(span_tree.borrow().children.len(), 2);
        assert_eq!(
            span_tree.borrow().children[1].borrow().id,
            String::from("span-id-2")
        );
        assert_eq!(
            span_tree.borrow().children[0].borrow().id,
            String::from("span-id-3")
        );
    }

    #[test]
    fn test_million_spans_len() {
        let mut span_ids = Vec::new();
        let trace_id = "trace_id_1";
        let items = 100000;
        for i in 0..items {
            span_ids.push(i.to_string());
        }

        let mut span_logs: Vec<SpanLog> = Vec::new();
        let mut last_span = None;
        for i in 0..items {
            let span_log = SpanLog {
                trace_id: trace_id,
                span_id: span_ids[i].as_str(),
                parent_id: last_span,
            };
            last_span = Some(&span_log.span_id);
            span_logs.push(span_log);
        }
        println!("Start build");
        let span_tree = build_tree_stack(&span_logs);
        println!("End build");
        std::mem::drop(span_tree);
    }
}
