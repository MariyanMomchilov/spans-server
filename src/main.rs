use std::env;

use crate::tcp_server::star_server;

mod commander;
mod consts;
mod msg_proto;
mod repository;
mod span_tree;
mod tcp_server;
mod visualise;

fn main() {
    let mode = env::var("mode").unwrap_or(String::from("server"));
    if mode.as_str() == "cli" {
        let trace_id = env::var("trace_id").unwrap();
        println!("Running in cli mode for trace id {trace_id}");
        visualise::visualise_trace_id(trace_id);
        return;
    }
    star_server("127.0.0.1:3000", 2).unwrap();
}
