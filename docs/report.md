Document Question Answering System in Rust
Section 1 — Introduction
1.1 Problem Statement

Organizations store important information inside documents such as Word files. Academic calendars contain large amounts of information including:

Holidays

Graduation dates

Term start and end dates

Important academic deadlines

Finding information manually requires:

Opening multiple documents

Scrolling through pages

Searching manually

This process is slow and inefficient.

The goal of this project is to build a Document Question Answering System that allows users to ask questions and automatically retrieve answers from Word documents.

________________________________________________________________
1.2 Motivation

Academic calendars contain hundreds of entries.

Examples include:

Graduation ceremonies

Holidays

Term dates

Institutional events

Students and staff often need quick access to this information.

Manual searching wastes time.

This project demonstrates how software can automatically extract and search document information.

________________________________________________________________
1.3 Overview of Approach

The system works in four main stages:

Document Loading

Text Extraction

Event Detection

Question Answering

Workflow:

Word Documents
      ↓
XML Extraction
      ↓
Event Detection
      ↓
Event Database
      ↓
User Question
      ↓
Search Engine
      ↓
Answer

________________________________________________________________
1.4 Key Design Decisions

Several important decisions were made.

Decision 1 — Use Rust

Rust was chosen because:

Fast performance

Memory safety

Reliability

Rust is suitable for data processing systems.

Decision 2 — Rule-Based System

Instead of machine learning, a rule-based system was used.

Reasons:

Simpler implementation

Easier debugging

Faster development

Decision 3 — DOCX Parsing

Word documents were processed directly.

DOCX files are ZIP archives containing XML files.

The system extracts:

word/document.xml
Decision 4 — Modular Design

The system was divided into modules:

main.rs
loader.rs
dataset.rs
tokenizer.rs

This improves:

Readability

Maintainability

Scalability

________________________________________________________________
Section 2 — Implementation
2.1 Architecture Details

System architecture:

+-------------+
| User Input  |
+-------------+
       |
       v
+-------------+
| main.rs     |
| Controller  |
+-------------+
       |
       v
+-------------+
| loader.rs   |
| Data Loader |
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
+-------------+
| Output      |
+-------------+

________________________________________________________________
2.2 Key Components
Component 1 — main.rs

Responsible for:

User interaction

Question processing

Search

Output

Example tasks: Read user input

Clean question text

Score events

Display results

Component 2 — loader.rs

Responsible for:

Reading Word documents

Extracting XML

Detecting events

Main function:

load_documents()

Returns:

Vec<String>

Each string is an event.

Example:

2024 AUTUMN GRADUATION
Component 3 — tokenizer.rs

Responsible for:

Breaking text into words

Example:

Input:

Autumn Graduation 2024

Output:

["Autumn","Graduation","2024"]
Component 4 — dataset.rs

Responsible for:

Managing training data structures

Used for:

Future machine learning extension

2.3 Data Pipeline

The data pipeline contains multiple steps.

________________________________________________________________
Step 1 — Document Processing

The system reads Word documents.

Files used:

calendar_2024.docx

calendar_2025.docx

calendar_2026.docx

Step 2 — DOCX Extraction

DOCX files contain XML.

Extraction process:

DOCX File
   ↓
ZIP Archive
   ↓
word/document.xml
   ↓
Text Extraction
Step 3 — Event Detection

The system searches for keywords.

Keywords:

graduation

holiday

term

start

end

day

Example detected event:

START OF TERM 1
Step 4 — Noise Filtering

Administrative events are removed.

Filtered words:

committee

meeting

board

planning

This improves accuracy.

________________________________________________________________
2.4 Tokenization Strategy

Tokenization breaks text into words.

Example:

When is graduation?

Becomes:

["graduation"]

Removed words:

when

is

the

a

an

This improves matching.

________________________________________________________________
2.5 Training Data Generation

This project uses a rule-based system.

No machine learning training was required.

However:

Events extracted from documents act as a dataset.

Dataset structure:

Vec<String>

Example:

[
"2024 AUTUMN GRADUATION",
"START OF TERM 1",
"HUMAN RIGHTS DAY"
]

________________________________________________________________
2.6 Training Strategy

No neural network training was used.

Instead:

A scoring algorithm was implemented.

________________________________________________________________
Scoring System

Each event receives a score.

Example:

Question:

graduation 2024

Event:

2024 AUTUMN GRADUATION

Score:

2

Higher score = better match.

________________________________________________________________
Hyperparameters

Since this is rule-based:

No learning rate used.

No epochs used.

However:

Search configuration:

Parameter	Value
Minimum score	1
Sort method	Descending
Duplicate removal	Enabled

________________________________________________________________
Optimization Strategy

Optimizations included:

Removing noise events

Filtering meetings

Sorting by score

________________________________________________________________
Challenges Faced
Challenge 1 — DOCX Format

Problem:

DOCX files contain XML.

Solution:

Extract XML text.

Challenge 2 — Large XML Files

Problem:

Too much irrelevant data.

Solution:

Extract only text tags:

<w:t>
Challenge 3 — Poor Results

Problem:

Search returned wrong answers.

Solution:

Implemented scoring system.

Challenge 4 — Rust Errors

Problems included:

Module errors

Type errors

Import errors

Solution:

Correct module structure.

________________________________________________________________
Section 3 — Experiments and Results
3.1 Training Results

Since this project uses rule-based methods:

No training loss exists.

Instead performance was evaluated by testing questions.

Training Time

Loading documents:

Approximately:

1–3 seconds
Resources Used

System:

Standard laptop

CPU only

No GPU required

________________________________________________________________
3.2 Model Performance

Example Questions:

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

Found multiple matches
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

Found matches
Example 5

Question:

When is Human Rights Day?

Output:

HUMAN RIGHTS DAY

________________________________________________________________
3.3 What Works Well

The system performs well for:

Graduation queries

Holiday queries

Term dates

Reasons:

Strong keyword detection

Event filtering

Scoring system

________________________________________________________________
3.4 Failure Cases

Some failures occur.

Example:

How many HDC meetings?

Problems:

Meeting events filtered

Abbreviations unclear

Another Failure

Example:

Tell me important events

Problem:

Too vague.

3.5 Configuration Comparison

Two configurations were tested.

________________________________________________________________
Configuration 1 — Basic Search

Method:

Simple matching.

Result:

Many wrong answers

No ranking

Configuration 2 — Scored Search

Method:

Score-based matching.

Result:

Better accuracy

Relevant results first

________________________________________________________________
Section 4 — Conclusion
4.1 What Was Learned

This project provided experience with:

Rust programming

File processing

XML parsing

Data structures

Software architecture

________________________________________________________________
4.2 Challenges Encountered

Main challenges:

DOCX parsing

XML complexity

Search accuracy

________________________________________________________________
4.3 Potential Improvements

Future improvements:

Improvement 1

Better text extraction.

Improvement 2

Natural language processing.

Improvement 3

Machine learning model.

Improvement 4

Better filtering.

Improvement 5

User interface.

________________________________________________________________
4.4 Future Work

Future work could include:

Neural networks

Chatbot interface

Web application

Real-time search