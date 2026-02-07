use std::{
    cell::RefCell,
    collections::HashMap,
    rc::{Rc, Weak},
    vec,
};

#[derive(Debug)]
pub struct SpanLog {
    pub trace_id: String,
    pub span_id: String,
    pub id: usize,
    pub parent_id: Option<String>,
    pub start: Option<String>,
    pub end: Option<String>,
}

impl<'a> PartialEq for SpanLog {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for SpanLog {}

impl PartialOrd for SpanLog {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(if self.id == other.id {
            std::cmp::Ordering::Equal
        } else if self.id < other.id {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        })
    }
}

impl<'a> Ord for SpanLog {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self.id == other.id {
            std::cmp::Ordering::Equal
        } else if self.id < other.id {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        }
    }
}

impl SpanLog {
    const ROOT_PARENT_STR_ID: &'static str = "__ROOT__";

    pub fn from_map(map: HashMap<String, String>, id: usize) -> SpanLog {
        SpanLog {
            trace_id: map.get("trace_id").unwrap().clone(),
            span_id: map.get("span_id").unwrap().clone(),
            id,
            parent_id: map.get("parent_id").map(|s| s.clone()),
            start: map.get("start").map(|s| s.clone()),
            end: map.get("end").map(|s| s.clone()),
        }
    }

    fn find_root_span_log(span_logs: &Vec<SpanLog>) -> Option<&SpanLog> {
        span_logs.iter().find(|log| log.parent_id.is_none())
    }

    fn build_children_map(span_logs: &Vec<SpanLog>) -> HashMap<String, Vec<&SpanLog>> {
        let mut result = HashMap::<String, Vec<&SpanLog>>::new();
        for log in span_logs.iter() {
            let parent_str = log
                .parent_id
                .as_ref()
                .map(|s| s.clone())
                .unwrap_or(SpanLog::ROOT_PARENT_STR_ID.to_string());

            if let Some(v) = result.get_mut(parent_str.as_str()) {
                v.push(log);
            } else {
                result.insert(parent_str, vec![log]);
            }
        }
        result
    }
}

#[derive(Debug)]
pub struct SpanNode<'a> {
    pub trace_id: &'a str,
    pub id: &'a str,
    pub parent: Option<Weak<RefCell<SpanNode<'a>>>>,
    pub children: Vec<Rc<RefCell<SpanNode<'a>>>>,
    pub start: Option<i128>,
    pub end: Option<i128>,
}

#[derive(Debug, PartialEq)]
pub enum SpanTreeError {
    NoRootError,
    MultipleRootError,
}

impl<'a> SpanNode<'a> {
    fn from_log(log: &'a SpanLog) -> Self {
        SpanNode {
            trace_id: log.trace_id.as_str(),
            id: log.span_id.as_str(),
            parent: None,
            children: Vec::new(),
            start: if log.start.is_none() {
                None
            } else {
                log.start
                    .as_ref()
                    .unwrap()
                    .parse::<i128>()
                    .map_or(None, |val| Some(val))
            },
            end: if log.end.is_none() {
                None
            } else {
                log.end
                    .as_ref()
                    .unwrap()
                    .parse::<i128>()
                    .map_or(None, |val| Some(val))
            },
        }
    }

    pub fn build_tree_stack(
        span_logs: &'a Vec<SpanLog>,
    ) -> Result<Rc<RefCell<SpanNode<'a>>>, SpanTreeError> {
        let root_span = SpanNode::validate_root(span_logs)?;

        let root_span_node = Rc::new(RefCell::new(SpanNode::from_log(root_span)));

        let mut span_stack: Vec<Rc<RefCell<SpanNode<'a>>>> = Vec::new();
        span_stack.push(Rc::clone(&root_span_node));

        let child_map = SpanLog::build_children_map(span_logs);

        while !span_stack.is_empty() {
            let top = span_stack.pop().unwrap();

            // Set parent's child
            if let Some(p) = &top.borrow().parent {
                if let Some(p_rc) = p.upgrade() {
                    p_rc.borrow_mut().children.push(Rc::clone(&top));
                }
            }

            let children = child_map.get(top.borrow().id);
            match children {
                Some(vec_ref) => {
                    for ch in vec_ref.into_iter().rev() {
                        let mut node = SpanNode::from_log(ch);
                        node.parent = Some(Rc::downgrade(&top));
                        let node_rc_ref = Rc::new(RefCell::new(node));
                        span_stack.push(node_rc_ref);
                    }
                }
                None => {}
            };
        }

        Ok(root_span_node)
    }

    fn validate_root(span_logs: &'a Vec<SpanLog>) -> Result<&'a SpanLog, SpanTreeError> {
        let count = span_logs.iter().filter(|s| s.parent_id.is_none()).count();
        if count == 0 {
            Err(SpanTreeError::NoRootError)
        } else if count > 1 {
            Err(SpanTreeError::MultipleRootError)
        } else {
            Ok(SpanLog::find_root_span_log(span_logs).unwrap())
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works_stack() {
        let spans = vec![
            SpanLog {
                trace_id: "trace-id".to_string(),
                span_id: "span-id-1".to_string(),
                id: 1,
                parent_id: None,
                start: None,
                end: None,
            },
            SpanLog {
                trace_id: "trace-id".to_string(),
                span_id: "span-id-3".to_string(),
                id: 3,
                parent_id: Some("span-id-1".to_string()),
                start: None,
                end: None,
            },
            SpanLog {
                trace_id: "trace-id".to_string(),
                span_id: "span-id-4".to_string(),
                id: 4,
                parent_id: Some("span-id-2".to_string()),
                start: None,
                end: None,
            },
            SpanLog {
                trace_id: "trace-id".to_string(),
                span_id: "span-id-2".to_string(),
                id: 2,
                parent_id: Some("span-id-1".to_string()),
                start: None,
                end: None,
            },
        ];
        let span_tree = SpanNode::build_tree_stack(&spans).unwrap();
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
        let items = 1000000;
        for i in 0..items {
            span_ids.push(i.to_string());
        }

        let mut span_logs: Vec<SpanLog> = Vec::new();
        let mut last_span = None;
        for i in 0..items {
            let span_log = SpanLog {
                trace_id: trace_id.to_string(),
                id: i,
                span_id: span_ids[i].clone(),
                parent_id: last_span,
                start: None,
                end: None,
            };
            last_span = Some(span_log.span_id.clone());
            span_logs.push(span_log);
        }

        let span_tree = SpanNode::build_tree_stack(&span_logs);
        std::mem::drop(span_tree);
    }

    #[test]
    fn test_no_root() {
        let spans = vec![
            SpanLog {
                trace_id: "trace-id".to_string(),
                span_id: "span-id-1".to_string(),
                id: 1,
                parent_id: Some("span-id-2".to_string()),
                start: None,
                end: None,
            },
            SpanLog {
                trace_id: "trace-id".to_string(),
                span_id: "span-id-3".to_string(),
                id: 3,
                parent_id: Some("span-id-1".to_string()),
                start: None,
                end: None,
            },
        ];
        assert_eq!(
            SpanNode::build_tree_stack(&spans).unwrap_err(),
            SpanTreeError::NoRootError
        )
    }

    #[test]
    fn test_no_spans() {
        let spans = vec![];
        assert_eq!(
            SpanNode::build_tree_stack(&spans).unwrap_err(),
            SpanTreeError::NoRootError
        )
    }

    #[test]
    fn test_multiple_roots() {
        let spans = vec![
            SpanLog {
                trace_id: "trace-id".to_string(),
                span_id: "span-id-1".to_string(),
                id: 1,
                parent_id: Some("span-id-2".to_string()),
                start: None,
                end: None,
            },
            SpanLog {
                trace_id: "trace-id".to_string(),
                span_id: "span-id-3".to_string(),
                id: 3,
                parent_id: None,
                start: None,
                end: None,
            },
            SpanLog {
                trace_id: "trace-id".to_string(),
                span_id: "span-id-2".to_string(),
                id: 2,
                parent_id: None,
                start: None,
                end: None,
            },
        ];
        assert_eq!(
            SpanNode::build_tree_stack(&spans).unwrap_err(),
            SpanTreeError::MultipleRootError
        )
    }
}
