use std::fs::File;
use std::env;
use std::process::ExitCode;
use std::io::{BufReader, BufRead};

fn main() -> ExitCode {
    
    let args: Vec<String> = env::args().collect();
    if args.len() <= 1{
        println!("File path is mandatory");
        return ExitCode::FAILURE;
    }

    let file_path: &String = &args[1];
    let file: File = File::open(file_path).expect("Error Reading the File");
    let reader = BufReader::new(file);

    let mut lcount: i32 = 0;
    let mut wcount: i32 = 0;
    let mut bcount: i32 = 0;
    let mut ccount: i32 = 0;

    for line in reader.lines(){
        match line{
            Ok(l) => {

                lcount+=1;

                for _word in l.split_ascii_whitespace(){
                    wcount+=1;
                }

                for _ch in l.chars(){
                    ccount+=1;
                }

                for _byt in l.bytes(){
                    bcount+=1;
                }
            }

            Err(e) => println!("Some Error Occured: {}", e) 
        }
    }

    println!("Line Count: {}", lcount);
    println!("Word Count: {}", wcount);
    println!("Char Count: {}", ccount);
    println!("Byte Count: {}", bcount);

    ExitCode::SUCCESS 
}
