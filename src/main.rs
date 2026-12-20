use std::collections::HashMap;

fn main() {
    let mut contacts = HashMap::new();
    let mut args = std::env::args().skip(1);
    if let (Some(name), Some(contact)) = (args.next(), args.next()) {
        contacts.insert(name, contact);
    }
    for (name, contact) in contacts {
        println!("{name}: {contact}");
    }
}
