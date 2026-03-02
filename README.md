# word-doc-qa
Transformer Question Answering System in Rust using Burn

Project Overview

This project implements a Document Question Answering System written in Rust.

The system reads Word documents and allows users to ask questions about academic events.

Example questions:

When is graduation?

How many holidays are there?

When does term start?

How many graduations in 2024?

The system automatically searches the documents and returns relevant answers.

________________________________________________________________
Problem Statement

Organizations store important information inside documents such as Word files.

Finding information manually is slow and inefficient.

Users must:

Open documents

Scroll through pages

Search for dates

Compare multiple files

This project solves this problem by building an automatic question answering system.

The system:

Reads Word documents

Extracts important events

Answers user questions

________________________________________________________________
Motivation

Academic calendars contain hundreds of events.

Examples:

Holidays

Graduation ceremonies

Term dates

Important deadlines

Searching manually is time consuming.

This project demonstrates how software can automate document searching.

________________________________________________________________
Technologies Used
Programming Language: Rust was used to implement the system.

Reasons:

High performance

Memory safety

Reliability

________________________________________________________________
Libraries
ZIP Library

Used to read Word documents.

DOCX files are ZIP files containing XML.

The system extracts: word/document.xml

________________________________________________________________
System Architecture
User Question
      |
      v
+-------------+
| main.rs     |
| Question    |
| Processing  |
+-------------+
      |
      v
+-------------+
| loader.rs   |
| Document    |
| Extraction  |
+-------------+
      |
      v
+-------------+
| Events List |
+-------------+
      |
      v
+-------------+
| Search      |
| Engine      |
+-------------+
      |
      v
Answer

________________________________________________________________
Project Structure
src/
 ├── main.rs
 └── data/
      ├── loader.rs
      ├── tokenizer.rs
      └── dataset.rs

documents/
 ├── calendar_2024.docx
 ├── calendar_2025.docx
 └── calendar_2026.docx

_______________________________________________________________
How the System Works
Step 1 — Load Documents
The system loads Word documents:

calendar_2024.docx
calendar_2025.docx
calendar_2026.docx
Step 2 — Extract Text

DOCX files contain XML.

The system extracts text from: word/document.xml

________________________________________________________________
Step 3 — Detect Events

The system searches for academic events.

Examples:

Graduation

Holiday

Term start

Term end

Example stored event: 2024 AUTUMN GRADUATION

________________________________________________________________
Step 4 — Store Events

Events are stored in memory.

Data structure used:

Vec<String>
Step 5 — Ask Questions

User types a question:

Example:

When is graduation?

________________________________________________________________
Step 6 — Question Processing

The question is simplified.

Example:

Original: When is the graduation?

Processed:

graduation

Removed words:

when

is

the

a

an

________________________________________________________________
Step 7 — Search Engine

The system searches events.

Each event gets a score.

Example:

score += 1

Higher score means better match.

________________________________________________________________
Step 8 — Results

Best matching events are displayed.

Example:

AUTUMN GRADUATION
SPRING GRADUATION

________________________________________________________________
Features
Document Processing

Reads Word documents

Extracts XML

Detects events

________________________________________________________________
Question Answering

Supports: Date questions

Example: When is graduation?

________________________________________________________________
Counting Questions

Supports: How many graduations?

Example output: Found 4 matches

________________________________________________________________
Smart Search

Uses scoring system.

Better matches appear first.

________________________________________________________________
Noise Filtering

Administrative meetings removed.

Examples ignored:

Committee meetings

Planning meetings

Forums

Improves accuracy.

________________________________________________________________
Example Usage
Example 1

Question:

When is graduation?

Output:

AUTUMN GRADUATION
SPRING GRADUATION
Example 2

Question:

How many holidays?

Output:

Found 5 matches
Example 3

Question:

When does term start?

Output:

START OF TERM 1
START OF TERM 2
Example 4

Question:

How many graduations in 2024?

Output:

Found X matches
Example 5

Question:

When is Human Rights Day?

Output:

HUMAN RIGHTS DAY

________________________________________________________________
Installation
Step 1 — Install Rust

Install Rust from:

https://rust-lang.org
Step 2 — Clone Repository
git clone YOUR_REPOSITORY_URL
Step 3 — Enter Project
cd word-doc-qa
Step 4 — Run Project
cargo run

________________________________________________________________
Challenges Faced
Challenge 1 — DOCX Format

DOCX files contain XML.

Problem:

Hard to read directly.

Solution:

Extract XML text.

________________________________________________________________
Challenge 2 — Too Much Noise

Documents contain meetings.

Problem:

Wrong results.

Solution:

Filtering rules added.

________________________________________________________________
Challenge 3 — Poor Matching

Simple search gave wrong answers.

Solution:

Scoring system implemented.

________________________________________________________________
Challenge 4 — Rust Errors

Common errors:

Missing modules

Type errors

Solution:

Fixed imports and types.

________________________________________________________________
What I Learned

This project helped me learn:

Rust programming

File processing

XML parsing

Data structures

Debugging

Software architecture

________________________________________________________________
Future Improvements

Possible improvements:

Use Machine Learning

Better search algorithm

Faster processing

Web interface

Natural language understanding