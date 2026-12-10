use std::net::TcpStream;
use std::io::Write;
use std::io::Read;
use std::str;

fn main() {
    let mut connection = TcpStream::connect("127.0.0.1:8080").unwrap();  
    let message = b"Hello from Rust!";
    let expected_length = message.len();
    let mut total_received = 0;
    let mut buffer = [0u8; 1024];

    connection.write_all(message);
    
    while total_received < expected_length{
        let bytes = connection.read(&mut buffer[total_received..expected_length]).unwrap();
        if bytes == 0{
            break;
        }
        total_received += bytes;
    }

    let slice = &buffer[..total_received];

    match str::from_utf8(slice){
        Ok(text) => println!("Response: {}", text),
        Err(e) => println!("{e}"),
    }
}
