use std::fs::File;
use std::io::{self, prelude::*};
use std::path::Path;

fn main() {
    // Create a path to the desired file
    let path = Path::new("./src/");

    let binding=path.join("hello.txt");
    
    let display = binding.display();


    // // // Open the path in read-only mode, returns `io::Result<File>`
    let mut file = match File::open(&binding) {
        Ok(file) => file,
        Err(why) => panic!("couldn't open {}: {}", display, why),
    };

    // // // Read the file contents into a string, returns `io::Result<usize>`
    let mut s = String::new();

   match file.read_to_string(&mut s) {
        Err(why) => panic!("couldn't read {}: {}", display, why),
        Ok(_) => print!("{} contains:\n{}", display, s),
    }

}