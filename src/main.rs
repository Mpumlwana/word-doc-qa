mod data;

use std::io::stdin;
use data::loader::load_documents;

fn main() {

    println!("Loading documents...\n");

    let events: Vec<String> = load_documents();

    println!("Documents ready!\n");

    println!("Ask a question:");

    let mut question = String::new();

    stdin()
        .read_line(&mut question)
        .expect("Failed");


    // Save original question
    let original_question = question.clone();


    // Clean the question
    let question = question
        .to_lowercase()
        .replace("when", "")
        .replace("is", "")
        .replace("the", "")
        .replace("a", "")
        .replace("an", "")
        .replace("?", "")
        .trim()
        .to_string();


    // Detect counting questions
    let is_count_question =
        original_question
        .to_lowercase()
        .contains("how many");


    println!("\nSearching...\n");


    let question_words: Vec<&str> =
        question.split_whitespace().collect();


    // Store (score, event)
    let mut scored: Vec<(i32, String)> = Vec::new();

    for event in &events {

        let event_lower = event.to_lowercase();

        let mut score = 0;

        for q in &question_words {

            if event_lower.contains(q) {

                score += 1;

            }
        }

        if score > 0 {

            scored.push((score, event.clone()));

        }
    }


    // Sort best match first
    scored.sort_by(|a, b| b.0.cmp(&a.0));


    // Remove duplicates
    let mut results: Vec<String> = Vec::new();

    for (_, event) in scored {

        if !results.contains(&event) {

            results.push(event);

        }
    }


    // Output section
    if results.is_empty() {

        println!("No matching events found.");

    }
    else {

        // Show count if needed
        if is_count_question {

            println!(
                "Found {} matches\n",
                results.len()
            );

        }

        for event in results {

            println!("{}", event);

        }

    }


    println!("\nDone.");

}