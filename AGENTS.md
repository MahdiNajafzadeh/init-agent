project_name: init-agent
project_description: a command for initialize `AGENTS.md` file at projects as yaml file that can loadable & editable
programming_language: rust
stack: Rust
tools:
  pdf2txt: can convert pdf into text file
  cargo: Rust package manager
  git: Version control system
  mmdc: https://github.com/user/project
libs:
  inquire: It provides several different prompts in order to interactively ask the user for information via the CLI.
files:
  ./src/main.rs:
    description: entry point of project
    permission:
      read: human,agent
      write: human,agent
rules:
- write clean code
- before add new feature get confirm from human
- before add new dependencies get confirm from human
