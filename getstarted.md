⚡ CompileIt — Setup Guide

Install once. Compile anything. Execute everything.

Welcome, developer.

So you've decided to stop remembering compiler commands and let CompileIt do the remembering.

Excellent decision.

This guide will get CompileIt running on your system, install the required dependencies, and — most importantly — show you how to actually execute the binaries you just compiled.

Because compiling a program and then staring at it is not exactly the end goal.

📋 Requirements

CompileIt currently supports:

PlatformSupport🐧 Linux✅📱 Android (Termux)✅🪟 Windows❌ Not currently a target 

Windows support is not currently planned.

No offense to Windows.

We just have enough problems already.

📥 Installation

First, clone the repository:

git clone https://github.com/gopaldev90/Compileit.git 

Enter the project directory:

cd Compileit 

Give the setup script permission to execute:

chmod +x ./setup.sh 

Run the installer:

bash ./setup.sh 

And that's it.

CompileIt should now be installed according to the setup script.

Congratulations. You've successfully compiled your way into a simpler life.

🔧 Required Compilers

CompileIt is a build tool, not a magical compiler distribution.

It detects your language and invokes the appropriate toolchain underneath.

In other words, CompileIt does the remembering. Your system still needs the actual compilers.

🦀 Rust

Required:

cargo rustc 

⚡ C++

Choose either:

g++ 

or:

clang++ 

You don't need both.

Unless collecting compilers is your hobby.

🐹 Go

Required:

go 

Dependency summary

LanguageRequired toolsRustcargo, rustcC++g++ or clang++Gogo 

If these programs aren't installed, CompileIt cannot summon them through sheer optimism.

📦 Output Extensions

CompileIt intentionally uses custom executable extensions.

PlatformExtensionAndroid / Termux.axeLinux.mixe 

Example:

server.axe server.mixe 

Because apparently, even executables deserve a personality.

These are still executable binaries. The extension is just a filename convention, not a different executable format.

📝 Creating New Files

Tired of writing the same boilerplate?

Let CompileIt handle it.

compileit -newfile hello.cpp compileit -newfile main.rs compileit -newfile server.go 

No copy-pasting from Stack Overflow.

No empty files.

No manually constructing the same starting template for the 900th time.

Just create, write, compile.

⚡ Typical Workflow

The entire philosophy of CompileIt:

WRITE CODE │ ▼ COMPILE │ ▼ EXECUTE │ ▼ DISCOVER BUG │ ▼ FIX BUG │ ▼ REPEAT UNTIL COFFEE RUNS OUT 

Example:

compileit hello.cpp compileit main.rs compileit server.go compileit MyRustProject 

CompileIt automatically determines whether the input is:

A single source file.

A complete project.

No need to tell it.

It has eyes. Well, technically, file-system inspection.

📱 Termux Special: The chlao Command

Because compiling without executing is only half a victory.

Here's where things get interesting.

Android has a rather complicated relationship with executable files.

You compile your program.

The compiler succeeds.

The binary exists.

You feel accomplished.

Then:

Permission denied 

Beautiful.

Your program is alive, but Android won't let it leave the building.

Why does this happen?

Android shared storage is commonly mounted with the noexec option.

This prevents directly executing binaries from those locations.

For example:

/storage/emulated/0/ 

You can store your executable there.

You can copy it.

You can rename it.

You can even give it a promotion.

But executing it directly may be blocked.

Changing .axe to .exe, .bin, or .supercomputer won't help either.

The filesystem doesn't care about your naming creativity.

Introducing: chlao

CompileIt provides a helper function called chlao through startup.sh.

Its job is simple:

Take your compiled binary and execute it from an appropriate executable location.

Instead of manually copying binaries around and remembering where Android permits execution, you get one convenient command.

Step 1: Configure your shell

Open startup.sh and locate the chlao function.

Copy the complete function into your shell configuration file.

For Bash:

nano ~/.bashrc 

For Zsh:

nano ~/.zshrc 

Paste the function and save the file.

Step 2: Reload your shell

For Bash:

source ~/.bashrc 

For Zsh:

source ~/.zshrc 

You can now use chlao from your terminal.

Step 3: Execute your compiled binary

Compile your program:

compileit hello.cpp 

Then execute it:

chlao hello.axe 

That's it.

No manual copying.

No remembering special execution directories.

No negotiating with Android.

Just:

SOURCE CODE │ ▼ CompileIt │ ▼ hello.axe │ ▼ chlao │ ▼ PROGRAM RUNNING │ ▼ CPU GO BRRR 

CompileIt builds it. chlao runs it. You take the credit.

Technical note: chlao is a shell helper, not an Android security bypass. Its actual behavior depends on the implementation in startup.sh and the executable location it uses.

🐧 Linux Users

Linux generally doesn't have the same shared-storage noexec problem as Android.

Compile your program:

compileit server.go 

Run the resulting binary using your normal executable invocation:

./server.mixe 

Assuming the output directory permits execution and the file has executable permissions.

No special ceremony required.

Linux occasionally behaves like an operating system.

🧯 Troubleshooting

Because computers are cooperative right up until they aren't.

compileit: command not found

You probably haven't configured your shell environment.

Check that you've run:

bash ./startup.sh 

If the setup script installs the command through shell configuration, reload that configuration afterward.

cargo: command not found

Install Rust.

CompileIt cannot compile Rust using positive thoughts.

g++: command not found

Termux:

pkg install clang 

go: command not found

Termux:

pkg install golang 

Permission denied

Welcome to Android.

Your executable may be located in shared storage mounted with noexec.

Try executing it through:

chlao your_program.axe 

If the problem persists, check the helper's implementation, file permissions, architecture, and executable dependencies.

chlao: command not found

You probably forgot to add the function from startup.sh to your shell configuration.

Check:

type chlao 

If the shell reports that it cannot find the function, reload the correct configuration file.

Compilation fails

Check that:

The required compiler is installed.

Your source code actually compiles.

Your project structure is valid.

Your dependencies are available.

Sometimes the compiler is right.

We don't like admitting that, either.

🆘 Getting Help

Display CompileIt's help:

compileit -help 

Still experiencing problems?

Open an issue on GitHub:

https://github.com/gopaldev90/Compileit/issues

Please include:

Operating system and version.

Termux or Linux environment details.

Compiler version.

CompileIt version.

Complete error message.

Steps to reproduce the problem.

Screenshots showing only the last three characters of an error message are strongly discouraged.

We are developers, not forensic investigators.

☕ Final Words

You have installed CompileIt.

You have configured your compilers.

You have learned how to compile.

And, most importantly, you now know how to execute your compiled binaries.

Because what exactly were you planning to do after compiling?

Frame the executable?

Put it on your desktop as decoration?

Show it to your friends and say, "Look, it exists"?

No.

Compile it. Run it. Make it do something.

May your builds succeed, your linker cooperate, your binaries execute, and your segmentation faults occur only in someone else's code.

⚡ CompileIt

ONE COMMAND TO COMPILE THEM ALL.

CompileIt builds. chlao executes.

Because a compiled program deserves to live, not just exist.

