use std::{
    io::{self, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::{Arc, Mutex},
};

use crate::commander::Commander;

fn handle_client(stream: &mut TcpStream, remote_addr: SocketAddr) {
    let mut commander = Commander::from_stream(stream.try_clone().unwrap());
    loop {
        let response = commander.handle_query();
        if response.is_empty() {
            println!("Dropping ({})", remote_addr);
            return;
        }
        if let Err(e) = stream.write(response.as_bytes()) {
            println!("Dropping ({}) cause of error {}", remote_addr, e);
            return;
        }
    }
}

pub fn star_server(addr: &str, max_threads: usize) -> io::Result<()> {
    let listener: TcpListener = TcpListener::bind(addr)?;
    let mutex = Arc::new(Mutex::new(max_threads));

    while let Ok(client) = listener.accept() {
        let mut lock: std::sync::MutexGuard<'_, usize> = mutex.lock().unwrap();
        if *lock > 0 {
            *lock -= 1;
            std::mem::drop(lock);

            let mc = mutex.clone();
            std::thread::spawn(move || {
                let (mut stream, remote_addr) = client;
                handle_client(&mut stream, remote_addr);
                let mut lock = mc.lock().unwrap();
                *lock += 1;
            });
        }
    }

    Ok(())
}
