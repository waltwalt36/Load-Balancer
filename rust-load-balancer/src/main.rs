use std::net::TcpListener;
use std::io::Read;
use std::io::Write;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    println!("Server is listening...");
    let incoming = listener.accept();

    let (mut stream, address) = incoming.unwrap();
    println!("Client has connected from {address:?}!");

    let mut buffer = [0u8; 1024];
    let bytes = stream.read(&mut buffer).unwrap();

    let slice = &buffer[..bytes];
    let word = std::str::from_utf8(&slice).unwrap();

    println!("Bytes recieved: {bytes:?}");
    println!("Text received: {word:?}");

    stream.write_all(slice).unwrap();
}
