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

use regex::Regex;
use std::collections::HashMap;
use std::collections::HashSet;
use std::str::Chars;
use std::sync::OnceLock;

#[derive(Debug, PartialEq)]
pub struct IR {
    pub functions: HashMap<String, Function>,
    pub external_functions: HashSet<String>,
    pub config: Config,
}

impl Default for IR {
    fn default() -> Self {
        Self {
            functions: HashMap::new(),
            external_functions: HashSet::new(),
            config: Config::default(),
        }
    }
}

enum RootDef {
    Void,
    Fun(Function),
    Include,
    Linkin(String),
}

/*
impl RootDef {
    fn fun_body(&mut self, act: Action) {
        match self {
            Self::Fun(func) => func.body.push(act),
            _ => panic!("Can only use actions inside of a function"),
        }
    }
}*/

#[derive(Debug, PartialEq, Clone)]
enum DataType {
    Int,
    Str, // static' str ref/pointer
    Bool,
}

impl DataType {
    fn ident(&self) -> String {
        match self {
            Self::Int => "int".to_string(),
            Self::Str => "str".to_string(),
            Self::Bool => "bool".to_string(),
        }
    }

    fn isfree(&self) -> bool {
        match self {
            Self::Int | Self::Str | Self::Bool => true,
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Function {
    pub name: String,
    pub body: Vec<Action>,
    // holds compile-time types for analysis and outputs after
    typestack: Vec<DataType>,
    // holds externally dug/assumed input types
    deepstack: Vec<DataType>,
}

impl Function {
    // inputs in ergonomic order (right newest/top)
    fn consume_types(&mut self, inputs: &[DataType]) {
        let mut expect = Vec::with_capacity(inputs.len());
        let mut actual = Vec::with_capacity(inputs.len());
        for dt in inputs.iter() {
            if let Some(present) = self.typestack.pop() {
                actual.push(present.ident());
                expect.push(dt.ident());
            } else {
                self.deepstack.push(dt.clone());
            }
        }
        assert_eq!(expect, actual);
    }

    // inputs & outputs in ergonomic order (right newest/top)
    fn apply_types(&mut self, inputs: &[DataType], outputs: &[DataType], cfg: &Config) {
        self.consume_types(inputs);
        self.typestack.extend_from_slice(outputs);

        if self.typestack.len() > cfg.maxdatadepth {
            panic!("data stack overflow")
        }
    }

    fn snapshot(&self) -> TypeStateSnapshot {
        TypeStateSnapshot {
            typestack: self.typestack.clone(),
            deepstack: self.deepstack.clone(),
        }
    }
}

#[derive(PartialEq)]
struct TypeStateSnapshot {
    typestack: Vec<DataType>,
    deepstack: Vec<DataType>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum Action {
    ConstInt(String),
    ConstBool(bool),
    ConstStr(String),
    Call(String),
    CallExternal(String),
    // arithmetic
    Add,
    Sub,
    Mul,
    Div,
    // comparative
    Equal,
    MoreThan,
    MoreEqualThan,
    LessThan,
    LessEqualThan,
    // logical
    Not,
    Both, // and
    // Generic
    Swap,
    Copy,
    Drop,
    // blocks
    LoopStart,
    Exit,
    LoopEnd,

    ThenStart,
    ThenEnd,
}

struct Lexer<'a> {
    chars: Chars<'a>,
    strsep: bool, // string separation
    comsep: bool, // comment separation
    endsep: bool, // , block ending separtion
}

impl<'a> Lexer<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            chars: text.chars(),
            strsep: false,
            comsep: false,
            endsep: false,
        }
    }
}

impl Iterator for Lexer<'_> {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        let mut word = String::new();
        let mut isstring = false;
        let mut iscomment = false;

        // last word was separated with a new string definition,
        // and since we can simply void the iteration, we use this hack
        if self.strsep {
            word.push('\"');
            isstring = true;
            self.strsep = false;
        }

        // same as above

        if self.comsep {
            iscomment = true;
            self.comsep = false;
        }

        if self.endsep {
            self.endsep = false;
            return Some("end".into());
        }

        loop {
            match self.chars.next() {
                None => {
                    if iscomment {
                        panic!("Unclosed # comment")
                    }
                    if word.is_empty() {
                        return None;
                    }

                    return Some(word);
                }

                Some(letter) if iscomment => {
                    if letter == '#' {
                        iscomment = false;
                    }
                }

                Some('#') => {
                    if !word.is_empty() {
                        self.comsep = true;
                        return Some(word);
                    }
                    iscomment = true;
                }

                Some(letter) if isstring => {
                    word.push(letter);

                    if letter == '\"' {
                        return Some(word);
                    }
                }

                Some('\"') => {
                    if !word.is_empty() {
                        self.strsep = true;
                        return Some(word);
                    }
                    isstring = true;
                    word.push('\"');
                }

                Some(',') => {
                    if !word.is_empty() {
                        self.endsep = true;
                        return Some(word);
                    }
                    return Some("end".into());
                }

                Some(' ') | Some('\t') | Some('\r') | Some('\n') => {
                    if word.is_empty() {
                        continue;
                    }
                    return Some(word);
                }

                Some(other) => word.push(other),
            }
        }
    }
}

macro_rules! terminate_rd {
    ($IR:ident, $rd:ident) => {
        match $rd {
            RootDef::Fun(func) => {
                if func.name == "main" && func.deepstack.len() > 0 {
                    panic!("the main function must not expect outside types");
                }
                $IR.functions.insert(func.name.clone(), func);
            }

            RootDef::Linkin(symbol) => {
                $IR.external_functions.insert(symbol);
            }

            RootDef::Void => {}

            _ => todo!(),
        };

        //$rd = RootDef::Void; // safety in case we terminate without a new root defintion
    };
}

pub fn validate_identifier(s: String) -> Option<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$").unwrap());

    if re.is_match(&s) {
        Some(s)
    } else {
        None
    }
}

#[derive(Debug, PartialEq)]
pub struct Config {
    pub maxdatadepth: usize, // max number of items on the data stack, (pre)determined at compile time, removes need for bound checking
}

impl Default for Config {
    fn default() -> Self {
        Self { maxdatadepth: 1000 }
    }
}

enum BlockType {
    Loop,
    Then,
}

pub fn front_pass(code: &str) -> IR {
    let mut ir = IR::default();
    let mut lex = Lexer::new(code);
    let mut rd = RootDef::Void;
    let cfg = &mut ir.config; // could be removed in favor of ir.config, but im lazy
    let mut blockstack: Vec<(BlockType, TypeStateSnapshot)> = vec![];
    while let Some(word) = lex.next() {
        match word.as_ref() {
            "fun" => {
                terminate_rd!(ir, rd);
                rd = RootDef::Fun(Function {
                    name: validate_identifier(lex.next().expect("No function name provided"))
                        .expect("Invalid identifier for function name"),
                    body: vec![],
                    typestack: vec![],
                    deepstack: vec![],
                });
                continue;
            }

            "linkin" => {
                terminate_rd!(ir, rd);
                // TODO: we only handle function symbols for now
                rd = RootDef::Linkin(lex.next().expect("No external function symbol provided"));
                continue;
            }

            _ => {}
        }

        match rd {
            RootDef::Fun(ref mut f) => match word.as_ref() {
                n if "0123456789-".contains(n.chars().nth(0).unwrap()) => {
                    f.body.push(Action::ConstInt(n.to_string()));
                    f.typestack.push(DataType::Int);
                }

                t if t.chars().nth(0) == Some('\"') => {
                    if !t.ends_with('\"') {
                        panic!("Unterminated string");
                    }
                    let mut trimmed = String::from(t);
                    trimmed.remove(0);
                    trimmed.pop();
                    f.body.push(Action::ConstStr(trimmed));
                    f.typestack.push(DataType::Str);
                }

                "true" => {
                    f.apply_types(&[], &[DataType::Bool], cfg);
                    f.body.push(Action::ConstBool(true))
                }

                "false" => {
                    f.apply_types(&[], &[DataType::Bool], cfg);
                    f.body.push(Action::ConstBool(false))
                }
                
                "add" => {
                    f.apply_types(&[DataType::Int, DataType::Int], &[DataType::Int], cfg);
                    f.body.push(Action::Add)
                }
                
                "sub" => {
                    f.apply_types(&[DataType::Int, DataType::Int], &[DataType::Int], cfg);
                    f.body.push(Action::Sub);
                }
                
                "mul" => {
                    f.apply_types(&[DataType::Int, DataType::Int], &[DataType::Int], cfg);
                    f.body.push(Action::Mul)
                }
                
                "div" => {
                    f.apply_types(&[DataType::Int, DataType::Int], &[DataType::Int], cfg);
                    f.body.push(Action::Div)
                }

                "is" => {
                    f.apply_types(&[DataType::Int, DataType::Int], &[DataType::Bool], cfg);
                    f.body.push(Action::Equal)
                }

                ">" => {
                    f.apply_types(&[DataType::Int, DataType::Int], &[DataType::Bool], cfg);
                    f.body.push(Action::MoreThan)
                }

                ">=" => {
                    f.apply_types(&[DataType::Int, DataType::Int], &[DataType::Bool], cfg);
                    f.body.push(Action::MoreEqualThan)
                }

                "<" => {
                    f.apply_types(&[DataType::Int, DataType::Int], &[DataType::Bool], cfg);
                    f.body.push(Action::LessThan)
                }

                "<=" => {
                    f.apply_types(&[DataType::Int, DataType::Int], &[DataType::Bool], cfg);
                    f.body.push(Action::LessEqualThan)
                }

                "not" => {
                    f.apply_types(&[DataType::Bool], &[DataType::Bool], cfg);
                    f.body.push(Action::Not)
                }

                "both" => {
                    f.apply_types(&[DataType::Bool, DataType::Bool], &[DataType::Bool], cfg);
                    f.body.push(Action::Both)
                }

                "loop:" => {
                    blockstack.push((BlockType::Loop, f.snapshot()));
                    f.body.push(Action::LoopStart);
                }

                "exit" => {
                    f.body.push(Action::Exit);
                }

                "then:" => {
                    f.apply_types(&[DataType::Bool], &[], cfg);
                    f.body.push(Action::ThenStart);
                    blockstack.push((BlockType::Then, f.snapshot()));
                }

                "end" => {
                    let top = blockstack.pop().expect("end without beginning");
                    match top {
                        (BlockType::Loop, state) => {
                            if f.snapshot() != state {
                                panic!("Loops must not change the type state");
                            }
                            f.body.push(Action::LoopEnd);
                        }

                        (BlockType::Then, state) => {
                            if f.snapshot() != state {
                                panic!("Then statements must not change the type state");
                            }
                            f.body.push(Action::ThenEnd);
                        }
                    }
                }

                "swap" | "<>" | "><" => {
                    let [.., a, b] = f.typestack.as_slice() else {
                        println!("{:?}", f.typestack);
                        panic!("Need at least 2 known values to swap");
                    };
                    // inputs are top-first, outputs are top-last, so both are [b, a]
                    let types = [b.clone(), a.clone()];
                    f.apply_types(&types, &types, &cfg);
                    f.body.push(Action::Swap)
                }

                "copy" | ">>" => {
                    let top = f.typestack.last().expect("No known value for copy");
                    if top.isfree() {
                        f.body.push(Action::Copy);
                        f.apply_types(&[], &[top.clone()], cfg);
                    }
                }

                "drop" | "<<" => {
                    let top = f.typestack.last().expect("No known value for copy");
                    if top.isfree() {
                        f.body.push(Action::Drop);
                        f.apply_types(&[top.clone()], &[], cfg);
                    }
                }

                // reserved keywords

                // TODO: implement recurrsion only through spec keyword. Handle stack checking in.
                "recur" => todo!(),

                // block that holds kv pairs overwriting the deafult config
                "config" => todo!(),

                // TODO: deprecate when type annotations in linkins are stable
                "dropint" => {
                    f.apply_types(&[DataType::Int], &[], cfg);
                }

                "dropstr" => {
                    f.apply_types(&[DataType::Str], &[], cfg);
                }

                // if let guards are experimentals >:(
                fname if ir.functions.contains_key(fname) => {
                    let called = ir.functions.get(fname).unwrap();
                    f.apply_types(&called.deepstack, &called.typestack, cfg);
                    f.body.push(Action::Call(fname.to_string()));
                }

                // if let guards are experimentals >:(
                fname if ir.external_functions.contains(fname) => {
                    f.body.push(Action::CallExternal(fname.to_string()));
                }

                idk => panic!("Unknown word: {}", idk),
            },

            RootDef::Include => {
                todo!()
            }

            RootDef::Void => {}

            RootDef::Linkin(_) => panic!("should be unreachable (i think)"),
        }
    }
    terminate_rd!(ir, rd);
    return ir;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic;

    fn simpl_acts(code: &str) -> Vec<Action> {
        front_pass(&format!("fun main {}", code))
            .functions
            .get("main")
            .unwrap()
            .body
            .clone()
    }

    fn simpl_typestack(code: &str) -> Vec<DataType> {
        front_pass(&format!("fun foo {}", code))
            .functions
            .get("foo")
            .unwrap()
            .typestack
            .clone()
    }

    fn simpl_deepstack(code: &str) -> Vec<DataType> {
        front_pass(&format!("fun foo {}", code))
            .functions
            .get("foo")
            .unwrap()
            .deepstack
            .clone()
    }

    #[test]
    fn lexing_end() {
        let lex = Lexer::new("x,y x, ,y ,");
        assert_eq!(
            vec!["x", "end", "y", "x", "end", "end", "y", "end"],
            lex.collect::<Vec<String>>()
        )
    }

    #[test]
    fn linkin() {
        assert_eq!(
            front_pass("fun foo linkin park fun bar")
                .external_functions
                .len(),
            1
        ); // lol
    }

    #[test]
    fn number_push() {
        assert_eq!(
            *simpl_acts("42 -6 09"),
            [
                Action::ConstInt("42".to_string()),
                Action::ConstInt("-6".to_string()),
                Action::ConstInt("09".to_string())
            ]
        );
    }

    #[test]
    fn fun_type_consume() {
        // check internal for right ordering

        let mut foo = Function {
            body: vec![],
            deepstack: vec![],
            typestack: vec![DataType::Int, DataType::Str],
            name: "".to_string(),
        };

        foo.consume_types(&[DataType::Str, DataType::Int]);

        // simple type check for outputs
        assert_eq!(*simpl_typestack("10 5 add 2 mul"), [DataType::Int]);

        // check deep order
        assert_eq!(
            *simpl_deepstack("1 add mul mul"),
            [DataType::Int, DataType::Int, DataType::Int]
        );

        // function call
        front_pass("fun true\n1 1 is    fun check\n77 true not");
    }

    #[test]
    fn bools() {
        front_pass("fun main true false both");
    }

    #[test]
    fn lexing_base() {
        let lx = Lexer::new("abc \"one word\" xyz");
        assert_eq!(
            &lx.collect::<Vec<String>>(),
            &["abc", "\"one word\"", "xyz"]
        );
    }

    #[test]
    fn strings() {
        assert_eq!(
            simpl_acts("\"hello, world!\""),
            &[Action::ConstStr("hello, world!".to_string())]
        );

        let result = panic::catch_unwind(|| simpl_acts("\"unterminated string"));
        assert!(result.is_err());
    }
}
