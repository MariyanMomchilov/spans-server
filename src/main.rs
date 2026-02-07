use crate::tcp_server::star_server;

mod commander;
mod consts;
mod msg_proto;
mod repository;
mod span_tree;
mod tcp_server;

fn main() {
    star_server("127.0.0.1:3000", 2).unwrap();
}
