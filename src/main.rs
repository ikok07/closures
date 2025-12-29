use std::io::stdin;
use std::process::exit;

#[derive(Debug)]
struct Vault {
    password: String,
    treasure: String,
}

impl Vault {
    fn unlock<F>(self, procedure: F) -> Option<String>
    where F: FnOnce() -> String {
        let user_password = procedure();
        if self.password == user_password {
            return Some(self.treasure);
        }

        return None;
    }
}

fn main() {
    let vault = Vault {treasure: String::from("Gold"), password: String::from("Password")};

    match vault.unlock(|| {
        println!("Enter vault password:");
        let mut input = String::new();
        if let Err(err) = stdin().read_line(&mut input) {
            eprintln!("Something went wrong: {err}");
            exit(1);
        }
        return input.trim().to_string();
    }) {
        Some(treasure) => println!("Treasure: {treasure}"),
        None => println!("Incorrect password!")
    }
}
