use std::io;
fn main () {
    println!("Starting Position:(0,0)");
    let mut pan = 0.0 ;
    let mut tilt = 0.0 ;
    loop {
        println!(r#"
        [1] Pan left
        [2] Pan Right
        [3] Center
        [4] Tilt up
        [5] Tilt down
        [6] End program
        "#);
        let mut input = String::new();
        println!("Choose:");
        io::stdin().read_line(&mut input).unwrap();
        match input.trim() {
            "1" => {
                pan -= 1.0;
                println!("New position:({},{})",pan, tilt);
            } "2" => {
                pan += 1.0;
                println!("New position:({},{})",pan, tilt);
            } "3" => {
                pan = 0.0;
                tilt = 0.0;
                println!("New position:({},{})",pan, tilt);
            } "4" => {
                tilt += 1.0;
                println!("New position:({},{})",pan, tilt);
            } "5" => {
                tilt -= 1.0;
                println!("New position:({},{})",pan, tilt);
            } "6" => {
                println!("Ending program...");
                println!("Ending position:({},{})", pan, tilt);
                println!("Program Ended Successfully");
                break;
            } _ => {
                println!("Invalid Input")
            }
        }
    }
}