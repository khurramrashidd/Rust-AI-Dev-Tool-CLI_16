# 🦀 Rust AI Dev Tool CLI

A professional **Command Line AI Developer Tool written in Rust** that analyzes entire projects using the **Gemini API (gemini-3-flash-preview model)**.

This tool supports CLI arguments and commands, making it similar to real-world developer tools like `git` and `npm`.

This project is part of my **Rust learning journey (Day 16 Project)**.

---

## 🚀 Features

* CLI commands using `clap`
* Analyze full project (`analyze`)
* Generate quick summary (`summary`)
* Multi-language file support
* Skips unnecessary folders (`.git`, `target`)
* Handles large input safely
* Secure API key with `.env`

---

## 🛠 Built With

* **Rust**
* `clap`
* `reqwest`
* `serde_json`
* `dotenv`
* `walkdir`
* Google Gemini API

---

## ▶️ Usage

### Full Analysis

```bash
cargo run -- analyze --path <project_path>
```

### Summary Only

```bash
cargo run -- summary --path <project_path>
```

---

## 📸 Example

<img width="1918" height="923" alt="image" src="https://github.com/user-attachments/assets/4ea0ac01-e208-422b-b34a-d16d842b850c" />

---

## 🧠 Concepts Practiced

* CLI tool design (`clap`)
* Command-based architecture
* Multi-file processing
* AI integration
* Error handling

---

## 🔮 Future Improvements

* Add more commands (`fix`, `refactor`)
* Export results to file
* Add interactive mode
* Add streaming output

---

## 👨‍💻 Author

**Khurram Rashid**
