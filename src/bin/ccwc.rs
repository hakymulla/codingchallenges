use std::{env, fs::{self, File}, io::{self, BufRead, BufReader, Read, Write,}, process};

enum Source {
    File(String),
    Content(String)
}

fn c_command(file_name: &Source) -> Result<u64, io::Error> {
    let count = match file_name {
        Source::File(file) => {
            let mut buffer = Vec::new();
            let mut file = File::open(file)?;
            file.read_to_end(&mut buffer)?;
            buffer.capacity() as u64
        },
        Source::Content(_file) => {
            todo!()
        }
    };

    Ok(count)
}

fn l_command(file_name: &Source) -> Result<u64, io::Error> {

    let count = match file_name {
        Source::File(file) => {
            let mut buffer = Vec::new();
            let mut file = File::open(file)?;
            file.read_to_end(&mut buffer)?;
            buffer.lines().count()
        },
        Source::Content(file) => {
            file.lines().count()
        }
    };

    Ok(count as u64)
}

fn w_command(file_name: &Source) -> Result<u64, io::Error> {
    let count = match file_name {
        Source::File(file) => {
            let mut buffer = String::new();
            let mut file = File::open(file)?;
            let _ = file.read_to_string(&mut buffer).unwrap();
            let word_vec: Vec<&str> = buffer.split_ascii_whitespace().collect();
            word_vec.len() as u64
        },
        Source::Content(file) => {
            let word_vec: Vec<&str> = file.split_ascii_whitespace().collect();
            word_vec.len() as u64
        }
    };

    Ok(count)
}

fn m_command(file_name: &Source) -> Result<u64, io::Error> {
    let count = match file_name {
        Source::File(file) => {
            let mut buffer = String::new();
            let mut file = File::open(file)?;
            let _ = file.read_to_string(&mut buffer).unwrap();
            let char_count = buffer.chars().count();
            char_count as u64
        },
        Source::Content(file) => {
            file.chars().count() as u64
        }
    };

    Ok(count)
}

fn no_command(command_option: &str) -> Result<String, io::Error> {
    assert!(fs::exists(command_option).unwrap(), "Can't check existence of file does_not_exist.txt");
    // let file_name = commands.get(1).unwrap();
    let l = word_counter("-l", Source::File(command_option.to_string())).unwrap();
    let w = word_counter("-w", Source::File(command_option.to_string())).unwrap();
    let c = word_counter("-c", Source::File(command_option.to_string())).unwrap();

    let mut result = String::new();
    result.push_str(&"\t");
    result.push_str(&l.to_string());
    result.push_str(&"\t");
    result.push_str(&w.to_string());
    result.push_str(&"\t");
    result.push_str(&c.to_string());

    Ok(result)
}

fn word_counter(command_option: &str, file_name: Source) -> Result<u64, io::Error>{
    match command_option {
        "-c" => {
            c_command(&file_name)
        },
        "-l" => {
            l_command(&file_name)
        },
        "-w" => {
            w_command(&file_name)
        },
        "-m" => {
            m_command(&file_name)
        }
        _ => { 
            panic!(" Command Not Listed")
        }
    }
}

fn processor<R:BufRead + std::fmt::Debug, W: Write + std::fmt::Debug>(args: impl Iterator<Item=String>, input: &mut R, output: &mut W) -> io::Result<()> {
        let mut input_string = String::new();
        input.read_to_string(&mut input_string)?;

        let _ = output.flush();
        let commands:Vec<String> = args.collect();
        let command = commands.get(0).unwrap();

        if *command == "exit".to_string() {
            process::exit(0);
        }

        if commands.len() == 2 && input_string.is_empty() {
            let command_option = commands.get(1).unwrap();
            let result = no_command(command_option);
            writeln!(output, "\t{} {}", result.unwrap(), command_option)?;
        } 
        else {
            if !input_string.is_empty() {
                let command_option = commands.get(1).unwrap();
                let count = word_counter(command_option, Source::Content(input_string)).unwrap();
                writeln!(output, "\t{}", count)?;
            }  else {
                let command_option = commands.get(1).unwrap();
                let file_name = commands.get(2).unwrap();
                let count = word_counter(command_option, Source::File(file_name.to_string())).unwrap();
                writeln!(output, "\t{} {}", count, file_name)?;
            }
        }

    Ok(())
}

fn main() {
    let stdin = io::stdin();
    let mut input = BufReader::new(stdin.lock());

    let mut output = io::stdout();
    let args = env::args();
    processor(args, &mut input, &mut output).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{BufReader, Cursor};
 
    #[test]
    fn test_command_c() {
        let input_data = b"";
        let mut input = BufReader::new(Cursor::new(input_data));

        let mut output = Vec::new();
        let args: Vec<String>= vec!["ccwc".to_string(), "-c".to_string(), "src/bin/data/test.txt".to_string()];
        let _ = processor(args.into_iter(), &mut input, &mut output).unwrap();
        
        let output_vec = output.split_off(1);
        let output_str = String::from_utf8(output_vec).unwrap();
        assert_eq!(output_str, "342190 src/bin/data/test.txt\n");
    }

    #[test]
    fn test_command_l() {
        let input_data = b"";
        let mut input = BufReader::new(Cursor::new(input_data));

        let mut output = Vec::new();
        let args: Vec<String>= vec!["ccwc".to_string(), "-l".to_string(), "src/bin/data/test.txt".to_string()];
        let _ = processor(args.into_iter(), &mut input, &mut output).unwrap();
        
        let output_vec = output.split_off(1);
        let output_str = String::from_utf8(output_vec).unwrap();
        assert_eq!(output_str, "7145 src/bin/data/test.txt\n");
    }

    #[test]
    fn test_command_w() {
        let input_data = b"";
        let mut input = BufReader::new(Cursor::new(input_data));

        let mut output = Vec::new();
        let args: Vec<String>= vec!["ccwc".to_string(), "-w".to_string(), "src/bin/data/test.txt".to_string()];
        let _ = processor(args.into_iter(), &mut input, &mut output).unwrap();

        let output_vec = output.split_off(1);
        let output_str = String::from_utf8(output_vec).unwrap();
        assert_eq!(output_str, "58164 src/bin/data/test.txt\n");
    }

    #[test]
    fn test_command_m() {
        let input_data = b"";
        let mut input = BufReader::new(Cursor::new(input_data));

        let mut output = Vec::new();
        let args: Vec<String>= vec!["ccwc".to_string(), "-m".to_string(), "src/bin/data/test.txt".to_string()];
        let _ = processor(args.into_iter(), &mut input, &mut output).unwrap();
        
        let output_vec = output.split_off(1);
        let output_str = String::from_utf8(output_vec).unwrap();
        assert_eq!(output_str, "339292 src/bin/data/test.txt\n");
    }

    #[test]
    fn test_command_none() {
        let input_data = b"";
        let mut input = BufReader::new(Cursor::new(input_data));

        let mut output = Vec::new();
        let args: Vec<String>= vec!["ccwc".to_string(), "src/bin/data/test.txt".to_string()];
        let _ = processor(args.into_iter(), &mut input, &mut output).unwrap();
        
        let output_vec = output.split_off(1);
        let output_str = String::from_utf8(output_vec).unwrap();
        assert_eq!(output_str.to_string(), "\t7145\t58164\t342190 src/bin/data/test.txt\n".to_string());
    }
}