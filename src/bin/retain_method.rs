fn main() {
    let mut test = vec![1, 2, 3];
    let mut game_console = String::from("PlayStation");
    let mut deleted_chars = String::new();
    game_console.retain(|char| {
        if ['P', 'S', 't'].contains(&char) {
            deleted_chars.push(char);
            return false;
        }
        return true;
    });
    println!("{game_console}");
    println!("{deleted_chars}");
}