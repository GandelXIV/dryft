/*
* Copyright (C) 2025 Filip Chovanec
*
* This program is free software: you can redistribute it and/or modify
* it under the terms of the GNU General Public License as published by
* the Free Software Foundation, either version 3 of the License, or
* (at your option) any later version.
*
* This program is distributed in the hope that it will be useful,
* but WITHOUT ANY WARRANTY; without even the implied warranty of
* MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
* GNU General Public License for more details.
*
* You should have received a copy of the GNU General Public License
* along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

mod backends;
mod frontend;

use std::process::Command;
use std::path::Path;
use std::path::PathBuf;
use serde::Deserialize;
use std::fs;
use std::env;


#[derive(Debug, Deserialize)]
struct Target {
    backend: String,
    intermediate: PathBuf,
    stdlib: String,
    assemble: String,
    link: String,
    interpret: String,
}

fn bash(cmd: &str) {
    let output = Command::new("bash")
        .arg("-c")
        .arg(cmd)
        .output()
        .expect("Failed to execute bash");
    println!("{}", String::from_utf8_lossy(&output.stdout).to_string());
    println!("{}", String::from_utf8_lossy(&output.stderr).to_string());
}

fn compile(code: &str, targetpath: &Path) {
    let target: Target = toml::from_str(&fs::read_to_string(targetpath).unwrap()).unwrap();

    let bc = backends::BackendCode::from_str(&target.backend).unwrap();

    // TODO: rethink auto include
    let mut blob = include_str!("../std/io.dry").to_string();
    blob.push_str(code);

    let ir = frontend::front_pass(&blob);

    let cg = backends::back_pass(&ir, bc);
    std::fs::write(target.intermediate, cg).unwrap();
    bash(&target.stdlib);
    bash(&target.assemble);
    bash(&target.link);
}

fn main() {
    let arg = env::args().nth(1).expect("pls gib file tu compil >:(");
    let gcc = std::path::Path::new("src/targets/gcc.toml");
    compile(&fs::read_to_string(arg).unwrap(), &gcc);
    println!("Done!");
}
