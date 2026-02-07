use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;

use super::repository::SpanLogRepository;
use super::span_tree::SpanNode;

pub fn visualise_trace_id(trace_id: String) {
    let mut repo = SpanLogRepository::new(Path::new("./dist"));
    let spans = repo.get_spans(&trace_id);
    let root: Rc<RefCell<SpanNode<'_>>> = SpanNode::build_tree_stack(&spans).unwrap();
    visualise_span(&root, 0);
}

const PADDING: usize = 2;

fn visualise_span(span: &Rc<RefCell<SpanNode<'_>>>, level: usize) {
    let mut padded_str = String::new();
    for _ in 0..level {
        padded_str.push_str(format!("|{}", " ".repeat(PADDING)).as_str());
    }

    let ellapsed_time = if span.borrow().start.is_some() && span.borrow().end.is_some() {
        let b = span.borrow();

        Some(b.end.unwrap() - b.start.unwrap())
    } else {
        None
    };

    let ellapsed_time_str = format!(
        "({}ms)",
        match ellapsed_time {
            None => "N/A".to_string(),
            Some(v) => v.to_string(),
        }
    );

    println!("{}{} {}", padded_str, span.borrow().id, ellapsed_time_str);
    for ch in span.borrow().children.iter() {
        println!("{}|\\", padded_str);
        println!("{}| \\", padded_str);

        visualise_span(ch, level + 1);
    }
}
