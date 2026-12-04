use std::net::TcpListener;
use std::io::Read;
use std::io::Write;
use std::thread;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    println!("Server is listening...");

    loop {
        let incoming = listener.accept();

        let (mut stream, address) = incoming.unwrap();
        println!("Client has connected from {address:?}!");
        
        thread::spawn(move || {
            let mut buffer = [0u8; 1024];

            loop {       
                let bytes = stream.read(&mut buffer).unwrap();
                
                if bytes == 0{
                    break;
                }
        
                let slice = &buffer[..bytes];
    
                println!("Bytes recieved: {bytes:?}");
    
                stream.write_all(slice).unwrap();
            };
            println!("Connection ended");
        });
    }
}
