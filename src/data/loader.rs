use std::fs::File;
use std::io::Read;
use zip::ZipArchive;

pub fn load_documents() -> Vec<String> {

    let files = vec![
        "documents/calendar_2024.docx",
        "documents/calendar_2025.docx",
        "documents/calendar_2026.docx",
    ];

    let mut events: Vec<String> = Vec::new();

    for file_path in files {

        println!("Reading: {}\n", file_path);

        let file =
            File::open(file_path)
            .expect("Cannot open file");

        let mut archive =
            ZipArchive::new(file)
            .expect("Cannot open zip");


        let mut xml_file =
            archive
            .by_name("word/document.xml")
            .expect("Cannot find XML");


        let mut xml_text = String::new();

        xml_file
            .read_to_string(&mut xml_text)
            .expect("Cannot read XML");


        // Extract text tags
        let parts: Vec<&str> =
            xml_text.split("<w:t>").collect();


        for part in parts {

            if let Some(end) = part.find("</w:t>") {

                let text =
                    part[..end]
                    .trim();


                if text.is_empty() {
                    continue;
                }


                let lower =
                    text.to_lowercase();


                // Keep only meaningful academic events

                let is_event =

                    lower.contains("graduation")
                    || lower.contains("term")
                    || lower.contains("holiday")
                    || lower.contains("recess")
                    || lower.contains("exam")
                    || lower.contains("start")
                    || lower.contains("end")
                    || lower.contains("day");


                // Remove garbage

                let is_garbage =

                    lower.contains("committee")
                    || lower.contains("forum")
                    || lower.contains("board")
                    || lower.contains("meeting")
                    || lower.contains("management")
                    || lower.contains("xmlns")
                    || lower.contains("http");


                if is_event && !is_garbage {

                    events.push(text.to_string());

                }

            }

        }

        println!("Loaded {}\n", file_path);

    }


    events

}