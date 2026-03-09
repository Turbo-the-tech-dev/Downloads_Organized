# ⚙️ Steelworks Omega - Termux Utility Fleet & Memory Morphing

This workspace is a high-performance system for memory morphing and real-time telemetry, combined with a comprehensive collection of utility scripts for the Termux environment.

## 🧠 Project Overview

### 1. Steelworks Omega (Rust)
A high-performance system designed for memory manipulation and monitoring.
- **Main Technologies:** Rust (`parking_lot`, `tokio`, `crossbeam-channel`).
- **Key Binaries:**
  - `morpher-tui`: Terminal UI for state manipulation.
  - `ring-bench`: High-performance ring buffer benchmarking.
  - `hyperdrive-payload`: Fast payload injection and stress testing.
  - `vulkan-semaphores`: GPU synchronization primitives.
  - `ultimate-answer`: Project 42 utility.

### 2. Turbo Scripts (Utility Fleet)
A diverse set of scripts for Termux automation, AI tooling, and technical calculations.
- **Main Technologies:** Bash, Python, JavaScript (Node.js).
- **Functional Domains:**
  - **Droid Fleet:** Star Wars-themed assistants (e.g., `at-st-patrol`, `c3po-translator`).
  - **Electrical Engineering:** NEC-compliant calculators (`conduit_fill`, `voltage_drop`).
  - **AI Tooling:** Integrations for Gemini, DeepSeek, and Groq.
  - **System Maintenance:** Automated backups and directory organization.

---

## 🚀 Building & Running

### Rust Project (Steelworks Omega)
- **Build (Release):** `cargo build --release`
- **Run a specific tool:** `cargo run --bin <binary_name>` (e.g., `cargo run --bin morpher-tui`)
- **Test:** `cargo test`

### Utility Scripts (Turbo Scripts)
- **Permissions:** Ensure scripts are executable: `chmod +x scripts/*.sh`
- **Usage:** Run scripts directly from the `scripts/` directory: `./scripts/at-st-patrol.sh`
- **Python Tools:** Install dependencies (e.g., `requests`) and run: `python scripts/conduit_fill.py`

---

## 📂 Directory Structure

- `src/`: Rust source code for the Steelworks Omega binaries.
- `scripts/`: The Turbo Scripts collection (Bash, Python, JS).
- `docs/`: Architecture documentation and technical reference (Rust, Vulkan, Git).
- `PDFs/`, `Documents/`, `Other/`: Organized downloads (manuals, templates, technical papers).
- `Config/`, `Data/`: Project configuration and persistent state.

---

## 🛠️ Development Conventions

1. **Surgical Scripting:** Keep utility scripts focused, modular, and optimized for Termux (ARM architecture).
2. **Rust Standards:** Follow idiomatic Rust practices (Clippy, Rustfmt) and prioritize memory safety.
3. **Star Wars Persona:** Adhere to the "Droid" protocol for specialized automated assistants.
4. **Security:** Never hardcode API keys. Use environment variables (e.g., `GEMINI_API_KEY`, `DEEPSEEK_API_KEY`).
5. **Automation:** Use the provided maintenance scripts (e.g., `backup_project.sh`, `clean_project.sh`) for workspace management.
