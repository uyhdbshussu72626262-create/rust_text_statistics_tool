use std::collections::HashMap;
use std::io;
use std::time::{Duration, Instant};

mod data;
use data::is_stop_word;

pub struct Texts {
    pub text_chars_num: usize,
    pub words_num: usize,
    pub lines_num: usize,
    pub word_count: HashMap<String, usize>,
    pub differ_word_num: usize,
}

impl Texts {
    // methods for creating new instances
    fn new_text(input: String) -> (Self, Duration) {
        Texts::statistic_text(&input)
    }

    // statistic methods
    // 'text' refer to the text entered by the user
    fn statistic_text(text: &str) -> (Self, Duration) {
        // start time
        let start = Instant::now();

        // preheat lexicon
        let _ = is_stop_word("the");

        // count chars
        let text_chars_num: usize = text.chars().filter(|&c| c != '\n' && c != ' ').count();

        // counter("\n")
        let lines_num: usize = text.chars().filter(|&c| c == '\n').count();

        // calculate the frequency of occurrence for
        // each word that is not a stop of word
        let mut word_count: HashMap<String, usize> = HashMap::new();
        for word in text.split_whitespace() {
            let clean = normalize(word);
            if clean.is_empty() {
                continue;
            }
            if is_stop_word(&clean) {
                continue;
            }
            *word_count.entry(clean).or_insert(0) += 1;
        }

        let words_num: usize = word_count.values().sum();

        // different words
        let differ_word_num: usize = word_count.len();

        // end time
        let duration = start.elapsed();
        (
            Self {
                text_chars_num,
                words_num,
                lines_num,
                word_count,
                differ_word_num,
            },
            duration,
        )
    }

    // output result report
    fn statistic_output_report(&self) {
        println!("char count: {}", self.text_chars_num);
        println!("word count: {}", self.words_num);
        println!("line count: {}", self.lines_num);
        println!("differ word count: {}", self.differ_word_num);

        let mut pairs: Vec<_> = self.word_count.iter().collect();
        pairs.sort_by(|a, b| b.1.cmp(a.1));
        for (word, n) in pairs {
            println!("{}: {}", word, n);
        }
    }
}

// util function
fn normalize(word: &str) -> String {
    word.trim_matches(|c: char| !c.is_alphabetic())
        .to_lowercase()
}
// input read function

/* Wraps the standard readline() function, which only reads a single line.
 *  Uses a loop to read input line by line,
 *  requiring the user to enter "END" at the end to mark the end of the text.
 *  Concatenates all lines into a single string for subsequent statistics/processing.
 */
fn read_user_input() -> Result<String, std::io::Error> {
    println!("Please enter the text you wish to analyze (end with 'end')");
    let mut lines = String::new();

    loop {
        // create a mutable empty string buffer for the current line
        let mut line = String::new();
        std::io::stdin().read_line(&mut line)?;

        // trim leading and trailing whitespace
        let trimmed = line.trim();

        if trimmed.is_empty() {
            continue;
        }
        // break out of the loop if the input matches "end"
        if trimmed.eq_ignore_ascii_case("end") {
            break;
        }

        lines.push_str(trimmed);

        // Append a newline character to separate each line in the resulting text
        lines.push('\n');
    }
    if lines.trim().is_empty() {
        println!("no valid input was detected！！！");
    }
    Ok(lines)
}

fn main() -> Result<(), io::Error> {
    println!("------ RS-text-tool -------");
    println!("Hello, CLI Test Statistics!");

    // menu
    loop {
        println!("\nSelected menu:");
        println!("1. continue to use");
        println!("2. exit!");

        let mut input_option = String::new();
        // read_line return the number of bytes read
        if io::stdin().read_line(&mut input_option)? == 0 {
            println!("\nEOF detected, bye!");
            break;
        }

        match input_option.trim().parse::<u32>() {
            Ok(1) => {
                let input = read_user_input()?;
                if input.trim().is_empty() {
                    println!("no content available for statistics; return to menu");
                    continue; // return menu
                }
                let (input_text, duration) = Texts::new_text(input);
                input_text.statistic_output_report();

                println!("text statistics processing time is:{:?}", duration);
            }
            Ok(2) => {
                println!("exit program!");
                break;
            }
            Ok(n) => println!("Option {} doesn't exist!", n),
            Err(_) => println!("please input number 1 or number 2"),
        }
    }
    Ok(())
}
