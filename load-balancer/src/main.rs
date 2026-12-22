use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::net::TcpListener;
use std::net::TcpStream;
use std::net::Shutdown;
use std::thread;
use std::io;

fn main() {
    let listener = TcpListener::bind("127.0.0.1:8080").unwrap();
    println!("Server is listening...");

    let backends = Arc::new(Mutex::new(HashMap::<&str, usize>::new()));
    
    {
        let mut map = backends.lock().unwrap();

        map.insert("127.0.0.1:8081", 0);
        map.insert("127.0.0.1:8082", 0);
        map.insert("127.0.0.1:8083", 0);


        for (address, count) in map.iter(){
            println!("{address}: {count}");
        }
    }
    
    /* let mut counter = 0;

    loop {
        let incoming_connection = listener.accept();
        let (mut incoming_stream, address) = incoming_connection.unwrap();
        
        println!("Client has connected from {address:?}!");
        
        //let index = counter % backends.len();
        //let backend_address = backends[index];

        //counter = (counter + 1) % backends.len();

        //let mut outgoing_connection = TcpStream::connect(backend_address).unwrap();

        // Cloned streams
        let mut cloned_incoming = incoming_stream.try_clone().unwrap();
        let mut cloned_outgoing = outgoing_connection.try_clone().unwrap();

        // Spawn two threads
        thread::spawn(move || {
            match io::copy(&mut incoming_stream, &mut outgoing_connection){
                Ok(bytes) => {
                    println!("Bytes transferred: {bytes}");
                    
                    match outgoing_connection.shutdown(Shutdown::Write){
                        Ok(()) => println!("Write side shut down successfully"),
                        Err(e) => println!("{e}"),
                    }
                }
                Err(e) => println!("{e}"),
            }
        });

        thread::spawn(move || {
            match io::copy(&mut cloned_outgoing, &mut cloned_incoming){
                Ok(bytes) => {
                    println!("Bytes transferred: {bytes}");

                    match cloned_incoming.shutdown(Shutdown::Write){
                        Ok(()) => println!("Write side shut down successfully"),
                        Err(e) => println!("{e}"),
                    }
                }
                Err(e) => println!("{e}"),
            }
        });        
    } */
}
