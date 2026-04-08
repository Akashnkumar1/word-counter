use std::env;
use std::fs::File;
use std::io::Read;


fn main() {

    println!("👋🏻 Welcome to Word Count!");

    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        println!("❌ Please specify a filename under <file_path>");
        return;
    }

    let filename = &args[1];
    println!("📂 Reading file: {}", filename);

    let mut f = File::open(filename).expect("❌ File not found");

    let mut contents = String::new();
    f.read_to_string(&mut contents)
    .expect("❌ Something went wrong reading the file");

    let count_words = count_words(&contents);

    println!("{}", count_words);

}

fn count_words(contents: &str) -> usize {
    contents.split_whitespace().count()
}
