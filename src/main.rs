#![allow(unused)]

use std::sync::mpsc;
use std::sync::mpsc::{Sender, Receiver, TryRecvError};
use std::time::Duration;
use std::thread;
/*fn main() {
    let (tx, rx): (Sender<String>, Receiver<String>) = mpsc::channel();

    thread::spawn(move || {
        thread::sleep(Duration::from_secs(3));
        tx.send("Hello".to_string()).unwrap();
    });
    loop {
        match rx.try_recv() {
            Ok(msg) => println!("Received message: {:#?}", msg),
            Err(TryRecvError::Empty) => println!("No message received"),
            Err(TryRecvError::Disconnected) => {
                println!("desconectado");
                break;
            },

        }
    }
    println!("Sent message: {:#?}", rx.recv());
}
*/

fn main() {
    let (tx, rx): (Sender<String>, Receiver<String>) = mpsc::channel();
    for i in 0..3 {
        let tx_clone = tx.clone();
        thread::spawn(move || {
            thread::sleep(Duration::from_secs(3));
            tx_clone.send(format!("Hello {}", i)).unwrap();
        });
    }

    std::mem::drop(tx);
    loop {
        match rx.recv() {
            Ok(msg) => println!("Received message: {:#?}", msg),
            Err(err) => {
                println!("err {:#?}", err)
            },
        }
    }
}