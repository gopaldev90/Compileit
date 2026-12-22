⚡ CompileIt

One command to compile them all.

Stop remembering compiler commands. Start compiling.

CompileIt is a lightweight, multi-language build tool written in Rust.

Its mission is simple:

Take different languages, different compilers, different build systems, and put them behind one command.

Because remembering compiler commands is apparently a full-time job nobody applied for.

             YOUR CODE
                │
                ▼
        ┌───────────────┐
        │   CompileIt   │
        └───────┬───────┘
                │
          DETECT LANGUAGE
                │
          DETECT PROJECT
                │
                ▼
        SELECT BUILD SYSTEM
                │
                ▼
          COMPILE EVERYTHING
                │
                ▼
          EXECUTABLE READY

One command. Multiple languages. Fewer brain cells wasted.

---

🚀 Why CompileIt?

Let's be honest.

Every programming language has its own compilation ritual.

cargo build --release
cargo run

g++ main.cpp -o main

go build

Different commands. Different flags. Different conventions.

And somehow, we're expected to remember all of them.

Excuse me?

I became a programmer to solve problems, not to memorize the entire population of compiler commands.

CompileIt fixes this.

compileit myproject
compileit hello.cpp
compileit server.go

That's it.

No language arguments.

No compiler command memorization.

No sacrificing a goat to the build system.

Just compile.

---

✨ Features

Feature| What it does
🧠 Automatic language detection| Knows what you're compiling.
📁 Project detection| Knows whether it's a project or a single file.
⚡ Unified interface| One command for multiple languages.
📝 Source generator| Creates language-specific boilerplate.
⏱️ Compilation timing| Measures how long your CPU suffered.
📦 Custom extensions| Gives executables unnecessarily cool names.
📱 Android support| Designed with Termux in mind.
🐧 Linux support| Works on desktop Linux too.

🌍 Supported Languages

CompileIt currently supports three languages.

Language| Single File| Project
🦀 Rust| ✅| ✅
⚡ C++| ✅| ✅
🐹 Go| ✅| ✅

Three languages. One interface.

No language discrimination. Just a strict requirement:

Your code must actually go through a compilation workflow that produces a standalone executable.

---

💻 Usage

The complicated part is writing the program.

The compilation part is CompileIt's problem.

🦀 Rust

Compile a project:

compileit myproject

Compile a single source file:

compileit hello.rs

⚡ C++

compileit hello.cpp

🐹 Go

compileit server.go

That's the entire interface.

You don't need to remember whether it's "cargo build", "g++", or "go build".

Just remember:

compileit

Your memory has better things to do.

---

🛠️ New File Generator

How many times have you created a file and typed the same boilerplate again?

Too many.

CompileIt can generate source templates instantly.

compileit -newfile hello.cpp
compileit -newfile server.go
compileit -newfile main.rs

Choose your filename.

Get your starting template.

Start writing actual code instead of performing archaeological reconstruction of your previous projects.

Boilerplate belongs in generators, not in your fingers.

---

⚙️ Configuration

CompileIt supports configurable build behavior.

For configuration instructions, available options, and setup details:

📖 ""getstarted.md"" (getstarted.md)

Custom Executable Extensions

CompileIt doesn't believe executables should all have boring names.

Platform| Extension
Android / Termux| ".axe"
Linux| ".mixe"

Example:

program.axe
program.mixe

Why?

Because:

server.axe

sounds like it could destroy an entire production environment.

And:

server

sounds like something your professor submitted in 2009.

We have standards.

---

📱 The Termux Situation

Android vs. Executable Files: An Unnecessary War

Android is an interesting operating system.

You compile a binary.

The compiler succeeds.

The file exists.

Everything looks perfect.

Then you execute it.

Permission denied

Ah yes.

The classic Android experience.

One common culprit is the "noexec" mount option on shared storage.

Android basically says:

- You can create executables.
- You can store executables.
- You can copy executables.
- You can stare at executables.
- You cannot necessarily run them from here.

Thanks, Android. Very helpful.

CompileIt is designed with this environment in mind and supports Android-specific output conventions.

Typical workflow:

 SOURCE CODE
      │
      ▼
 ┌───────────┐
 │ CompileIt │
 └─────┬─────┘
       │
       ▼
  BUILD SYSTEM
       │
       ▼
  program.axe
       │
       ▼
  CPU GO BRRR

A peace treaty between Termux and compilation.

Whether Android respects that treaty is another matter.

Important: An ".axe" extension does not bypass "noexec", filesystem restrictions, or executable permissions. Run binaries from an appropriate executable location.

---

🐍 Why No Python?

Because Python already has a build system.

It's called:

python script.py

And JavaScript?

node app.js

Congratulations.

You have successfully started your program.

No compilation command required.

No need to involve CompileIt.

🚫 The Official Anti-Interpreter Department™

CompileIt has a very strict admission policy.

We accept languages that produce standalone compiled artifacts through their build toolchains.

Language| Verdict
🦀 Rust| Welcome. Bring Cargo.
⚡ C++| Welcome. Bring your compiler flags. All 47 of them.
🐹 Go| Welcome. You look surprisingly organized.
🐍 Python| "python script.py". Please leave.
🟨 JavaScript| "node app.js". You know the way out.
☕ Java| Bytecode and JVM dependency. Not our target.

No hate toward interpreted languages.

No hate toward virtual machines.

They are perfectly respectable technologies.

They simply aren't the target of this project.

CompileIt has a CPU to keep busy.

---

🧠 Philosophy

Programming already has enough problems.

- Debugging mysterious segmentation faults.
- Fighting borrow checkers.
- Wondering why a program works on one machine but not another.
- Spending three hours finding a missing semicolon.
- Discovering that the bug was actually a missing semicolon.

We don't need another problem:

"Which command compiles this language again?"

If something annoys you every single day:

1. Automate it.
2. Make it reliable.
3. Never think about it again.

That's CompileIt.

Your job is to write code. CompileIt's job is to remember how to compile it.

---

📜 License

License: TBD

The legal department is currently one developer who has better things to do.

Until then, the project is powered by:

- ☕ Caffeine.
- 😤 Mild frustration.
- 🧠 Unnecessary automation.
- 🔁 Repeated compiler commands.
- 💻 A questionable relationship with Termux.
- 🔥 The belief that typing "cargo build --release" for the 10,000th time should be classified as a preventable tragedy.

---

<div align="center">⚡ CompileIt

ONE COMMAND TO COMPILE THEM ALL.

Write code. Compile binaries. Forget the rituals.

Because remembering compiler commands is not a programming skill.

Built with Rust. Powered by frustration.

</div>
