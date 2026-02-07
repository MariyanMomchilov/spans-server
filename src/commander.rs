use std::net::TcpStream;
use std::path::Path;

use crate::msg_proto::{ParseError, Query, QueryType};
use crate::span_tree::SpanLog;

use super::msg_proto::MsgParser;
use super::repository::SpanLogRepository;

pub struct Commander {
    repo: SpanLogRepository,
    parser: MsgParser<TcpStream>,
}

impl Commander {
    pub fn from_stream(stream: TcpStream) -> Self {
        Commander {
            repo: SpanLogRepository::new(Path::new("./dist")),
            parser: MsgParser::new(stream),
        }
    }

    pub fn handle_query(&mut self) -> String {
        let query = self.parser.parse_query();
        match query {
            Ok(q) => {
                if q.query_type == QueryType::SPAN {
                    self.handle_span_cmd(q)
                } else if q.query_type == QueryType::DROP {
                    String::new()
                } else {
                    self.handle_trace_cmd(q)
                }
            }
            Err(e) => self.handle_error(e),
        }
    }

    fn handle_span_cmd(&mut self, query: Query) -> String {
        let log = SpanLog::from_map(query.args, 0);
        self.repo.write_span(&log);
        MsgParser::<TcpStream>::respond_ok()
    }

    fn handle_trace_cmd(&mut self, query: Query) -> String {
        let spans = self.repo.get_spans(query.args.get("trace_id").unwrap());
        let mut response = String::new();
        response.push_str(&MsgParser::<TcpStream>::write_trace(&spans));
        response
    }

    fn handle_error(&mut self, e: ParseError) -> String {
        MsgParser::<TcpStream>::respond_err(e)
    }
}
