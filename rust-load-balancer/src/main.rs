use std::net::TcpListener;
use std::io::Read;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    println!("Server is listening...");
    let incoming = listener.accept();

    let (mut stream, address) = incoming.unwrap();
    println!("Client has connected from {address:?}!");

    let mut buffer = [0u8; 1024];
    let bytes = stream.read(&mut buffer).unwrap();

    println!("Bytes recieved: {bytes:?}");
}
