use hintleaf::catalog::find;
use std::process::ExitCode;
fn main() -> ExitCode {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [app, os, words @ ..] = args.as_slice() else {
        println!(
            "hintleaf <telegram|figma|vscode|codex|photoshop|finder|firefox> <mac|windows|linux> [query]"
        );
        return if args.is_empty() {
            ExitCode::SUCCESS
        } else {
            ExitCode::from(2)
        };
    };
    let mut group = "";
    for row in find(app, os, &words.join(" ")) {
        if row.group != group {
            group = row.group;
            println!("\n{group}");
        }
        println!("{:>20}  {}", row.shortcut, row.title);
    }
    if group.is_empty() {
        eprintln!("Нет совпадений в выбранном профиле и ОС.");
        return ExitCode::from(1);
    }
    ExitCode::SUCCESS
}
