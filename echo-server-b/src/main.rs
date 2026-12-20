use std::net::TcpListener;
use std::io::Read;
use std::io::Write;
use std::thread;

fn main() {
    // Create a TCP listener by binding to port 8082
    let listener = TcpListener::bind("127.0.0.1:8082").unwrap();
    println!("Server is listening...");

    loop {
        //Accept an incoming connection and store its byte stream and address in variables
        let incoming = listener.accept();
        let (mut stream, address) = incoming.unwrap();

        println!("Client has connected from {address:?}!");
        
        // Spawn a thread to take responsibility of creating a buffer and excecuting echo logic
        thread::spawn(move || {
            let mut buffer = [0u8; 1024];
            
            // Read byte stream into buffer and then return to client
            loop {       
                let bytes = stream.read(&mut buffer).unwrap();
                
                if bytes == 0{
                    break;
                }
        
                let slice = &buffer[..bytes];
    
                println!("Bytes recieved at server b: {bytes:?}");
    
                stream.write_all(slice).unwrap();
            };
            println!("Connection ended");
        });
    }
}
