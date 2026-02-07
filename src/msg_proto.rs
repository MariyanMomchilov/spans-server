/*
  Command:
  TRACE <trace-id>

  Response:
  OK
  <content length>
  <list length>
  <span-1>
  ...
  <span-2> | ERROR <content length> "No such trace"


  Commmand:
  SPAN
  <arg-num>
  <arg-1>
  <arg-2>
  ...
  <arg-n>

  Response: OK

  256 byte chunks
*/

use crate::span_tree::SpanLog;

use super::consts::{SPAN_FIELDS, TRACE_FIELDS};
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read},
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum QueryType {
    TRACE,
    SPAN,
    DROP,
}

#[derive(Debug)]
pub enum Response {
    Ok(),
    Error(String),
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    InvalidCommandError(String),
    InvalidArgError(String),
    ServerError(String),
}

#[derive(Debug)]
pub struct Query {
    pub query_type: QueryType,
    pub args: HashMap<String, String>,
}

pub struct MsgParser<T: Read> {
    reader: BufReader<T>,
}

impl<T: Read> MsgParser<T> {
    pub fn new(source: T) -> Self {
        MsgParser {
            reader: BufReader::new(source),
        }
    }

    pub fn parse_query(&mut self) -> Result<Query, ParseError> {
        let qtype = self.query_type()?;
        if qtype == QueryType::DROP {
            return Ok(Query {
                query_type: qtype,
                args: HashMap::new(),
            });
        }
        let qlen = self.arg_len()?;
        Ok(Query {
            args: self.args(qlen, &qtype)?,
            query_type: qtype,
        })
    }

    fn query_type(&mut self) -> Result<QueryType, ParseError> {
        let line = self.read_line()?;
        match line.as_str() {
            "SPAN" => Ok(QueryType::SPAN),
            "TRACE" => Ok(QueryType::TRACE),
            "" | "DROP" => Ok(QueryType::DROP),
            _ => Err(ParseError::InvalidCommandError(line)),
        }
    }

    pub fn respond_ok() -> String {
        "OK\n".to_string()
    }

    pub fn respond_err(e: ParseError) -> String {
        format!("ERROR \n{:?}\n", e)
    }

    fn arg_len(&mut self) -> Result<usize, ParseError> {
        let line = self.read_line()?;
        line.parse::<usize>().map_err(|_| {
            ParseError::InvalidArgError(format!("Len is not valid. Received {}", line).to_string())
        })
    }

    fn args(
        &mut self,
        mut len: usize,
        q_type: &QueryType,
    ) -> Result<HashMap<String, String>, ParseError> {
        let mut args = HashMap::new();
        while len != 0 {
            let line = self.read_line()?;
            match line.split_once(':') {
                Some((arg_name, arg_value)) => {
                    MsgParser::<T>::validate_arg_name(q_type, arg_name)?;
                    MsgParser::<T>::validate_arg_val(q_type, arg_value)?;
                    args.insert(arg_name.to_string(), arg_value.to_string());
                    len -= 1;
                }
                None => {
                    return Err(ParseError::InvalidArgError(format!(
                        "Line not splitted by ':'. Received {}",
                        line
                    )))
                }
            }
        }
        Ok(args)
    }

    fn validate_arg_name(q_type: &QueryType, name: &str) -> Result<(), ParseError> {
        if match q_type {
            QueryType::SPAN => SPAN_FIELDS.contains(&name),
            QueryType::TRACE => TRACE_FIELDS.contains(&name),
            QueryType::DROP => true,
        } {
            Ok(())
        } else {
            Err(ParseError::InvalidArgError(format!(
                "{:?} does not contain {}",
                q_type, name
            )))
        }
    }

    fn validate_arg_val(q_type: &QueryType, name: &str) -> Result<(), ParseError> {
        // skipped
        Ok(())
    }

    fn read_line(&mut self) -> Result<String, ParseError> {
        let mut result = String::new();
        let line = self.reader.read_line(&mut result);
        if let Err(e) = line {
            return Err(ParseError::ServerError(e.to_string()));
        }
        // removes newline
        if result.ends_with('\n') {
            result.pop();
        }
        Ok(result)
    }

    pub fn write_span(span: &SpanLog) -> String {
        let has_parent = !span.parent_id.is_none();
        let has_start = span.start.is_some();
        let has_end = span.end.is_some();
        let args = 2 + if has_parent { 1 } else { 0 } + if has_start { 1 } else { 0 } + if has_end { 1 } else { 0 };
        let mut result = format!(
            "SPAN\n{}\ntrace_id:{}\nspan_id:{}\n",
            args, span.trace_id, span.span_id
        );
        if has_parent {
            result.push_str(format!("parent_id:{}\n", span.parent_id.as_ref().unwrap()).as_str());
        }
        if has_start {
            result.push_str(format!("start:{}\n", span.start.as_ref().unwrap()).as_str());
        }
        if has_end {
            result.push_str(format!("end:{}\n", span.end.as_ref().unwrap()).as_str());
        }
        result
    }

    pub fn write_trace(spans: &Vec<SpanLog>) -> String {
        let spans_len = spans.len();

        let mut response = String::new();
        response.push_str(&MsgParser::<T>::respond_ok());
        response.push_str(&format!("TRACE\n{}\n", spans_len));
        for span in spans {
            response.push_str(&MsgParser::<T>::write_span(&span));
        }
        response
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stringreader::StringReader;

    #[test]
    fn it_parse_one_query() {
        let source = "SPAN\n2\ntrace_id:123-321\nspan_id:1";
        let mut parser = MsgParser::new(StringReader::new(source));
        let query = parser.parse_query().unwrap();
        assert_eq!(query.query_type, QueryType::SPAN);
        assert_eq!(query.args.len(), 2);
        assert_eq!(query.args.get("trace_id").unwrap(), &"123-321".to_string());
        assert_eq!(query.args.get("span_id").unwrap(), &"1".to_string());
    }

    #[test]
    fn it_parse_multipe_queries() {
        let source: &str = "SPAN\n2\ntrace_id:123-321\nspan_id:1\nSPAN\n2\ntrace_id:123-322\nspan_id:2\nSPAN\n3\ntrace_id:123-323\nspan_id:3\nparent_id:1";
        let mut parser = MsgParser::new(StringReader::new(source));

        let query = parser.parse_query().unwrap();
        assert_eq!(query.query_type, QueryType::SPAN);
        assert_eq!(query.args.len(), 2);
        assert_eq!(query.args.get("trace_id").unwrap(), &"123-321".to_string());
        assert_eq!(query.args.get("span_id").unwrap(), &"1".to_string());

        let query = parser.parse_query().unwrap();
        assert_eq!(query.query_type, QueryType::SPAN);
        assert_eq!(query.args.len(), 2);
        assert_eq!(query.args.get("trace_id").unwrap(), &"123-322".to_string());
        assert_eq!(query.args.get("span_id").unwrap(), &"2".to_string());

        let query = parser.parse_query().unwrap();
        assert_eq!(query.query_type, QueryType::SPAN);
        assert_eq!(query.args.len(), 3);
        assert_eq!(query.args.get("trace_id").unwrap(), &"123-323".to_string());
        assert_eq!(query.args.get("span_id").unwrap(), &"3".to_string());
        assert_eq!(query.args.get("parent_id").unwrap(), &"1".to_string());
    }

    #[test]
    fn it_fails_with_invalid_command() {
        let source = "SPANS\n2\ntrace_id:123-321\nspan_id:1";
        let mut parser = MsgParser::new(StringReader::new(source));
        let query = parser.parse_query();
        assert!(query.is_err());
        assert_eq!(
            query.err().unwrap(),
            ParseError::InvalidCommandError("SPANS".to_string())
        );
    }

    #[test]
    fn it_fails_with_invalid_arg() {
        let source = "SPAN\n3\ntrace_id:123-321\nspan_id:1\nunknown:a";
        let mut parser = MsgParser::new(StringReader::new(source));
        let query = parser.parse_query();
        assert!(query.is_err());
        assert_eq!(
            query.err().unwrap(),
            ParseError::InvalidArgError("SPAN does not contain unknown".to_string())
        );
    }

    #[test]
    fn it_writes_span_with_start_and_end() {
        let span = SpanLog {
            trace_id: "trace-1".to_string(),
            span_id: "span-1".to_string(),
            id: 1,
            parent_id: Some("parent-1".to_string()),
            start: Some("1700000000".to_string()),
            end: Some("1700000009".to_string()),
        };

        let encoded = MsgParser::<StringReader>::write_span(&span);
        let expected = "SPAN\n5\ntrace_id:trace-1\nspan_id:span-1\nparent_id:parent-1\nstart:1700000000\nend:1700000009\n";
        assert_eq!(encoded, expected);
    }
}
