use super::span_tree::SpanLog;
use std::collections::HashMap;
use std::fs::{create_dir_all, File, OpenOptions};
use std::io::{Read, Result, Seek, Write};
use std::path::Path;

pub struct SpanLogRepository {
    dir_path: String,
    open_files: HashMap<String, File>,
    options: OpenOptions,
}

impl SpanLogRepository {
    pub fn new(dir_path: &Path) -> Self {
        let mut obj = SpanLogRepository {
            dir_path: dir_path.to_str().unwrap().to_string(),
            open_files: HashMap::new(),
            options: OpenOptions::new(),
        };

        create_dir_all(dir_path).unwrap();
        obj.options.read(true).write(true).append(true).create(true);
        obj
    }

    pub fn get_spans(&mut self, trace_id: &'_ str) -> Vec<SpanLog> {
        let mut result = Vec::new();
        if let Ok(f_ref) = self.get_file(trace_id) {
            f_ref.seek(std::io::SeekFrom::Start(0)).unwrap();
            let mut buff = String::new();
            f_ref.read_to_string(&mut buff);
            for (i, log) in buff.lines().enumerate() {
                result.push(SpanLogRepository::to_span_log(log, i));
            }
        }
        result
    }

    pub fn write_span(&mut self, log: &SpanLog) {
        if let Ok(f_ref) = self.get_file(&log.trace_id) {
            f_ref.seek(std::io::SeekFrom::End(0)).unwrap();
            f_ref
                .write(SpanLogRepository::to_log(log).as_bytes())
                .unwrap();
            f_ref.write("\n".as_bytes()).unwrap();
        }
    }

    pub fn get_file(&mut self, trace_id: &str) -> Result<&mut File> {
        let mut full_path = String::new();
        full_path.push_str(&self.dir_path.as_str());
        full_path.push('/');
        full_path.push_str(trace_id);
        full_path.push_str(".log");

        if self.open_files.contains_key(full_path.as_str()) {
            return Ok(self.open_files.get_mut(&full_path).unwrap());
        }

        let file_ref = self.options.open(&full_path)?;
        self.open_files.insert(full_path.clone(), file_ref);
        Ok(self.open_files.get_mut(&full_path).unwrap())
    }

    fn to_span_log(log: &str, id: usize) -> SpanLog {
        let mut map: HashMap<String, String> = HashMap::new();
        log.split('|').for_each(|pair| {
            let (attr, val) = pair.split_once(':').unwrap();
            map.insert(attr.to_string(), val.to_string());
        });
        SpanLog::from_map(map, id)
    }

    fn to_log(log: &SpanLog) -> String {
        let mut attrs = Vec::<String>::new();

        attrs.push(format!("trace_id:{}", log.trace_id));
        attrs.push(format!("span_id:{}", log.span_id));
        if log.parent_id.is_some() {
            attrs.push(format!("parent_id:{}", log.parent_id.as_ref().unwrap()));
        }
        if log.start.is_some() {
            attrs.push(format!("start:{}", log.start.as_ref().unwrap()));
        }
        if log.end.is_some() {
            attrs.push(format!("end:{}", log.end.as_ref().unwrap()));
        }

        attrs.join("|")
    }
}
