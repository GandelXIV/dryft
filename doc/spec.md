## Syntax
Each bunch of characters together separated by whitespace is a "word" a program is a bunch of words 

words have 3 types:
- keyword -> begin definitions.
- - rooted -> top level -> fun, include
- - nested -> part of function bodies -> var, loop
- token -> a static word interepreted by a keyword -> ::
- identifier -> a dynamic word used to pass a name to a keyword -> (function name)
- call -> statements/expressions

```ebnf
 ;
(* ===== Lexical level ===== *)

letter     = "a".."z" | "A".."Z" ;
digit      = "0".."9" ;
word-char  = letter | digit | "_" ;

name       = letter , { word-char } ;

comment    = "#" , { any-char - newline } , (newline | EOF) ;
(* comments, like whitespace, are stripped between words - not part of `word` *)

string-literal = '"' , { string-char } , '"' ;
string-char    = any-char - '"' - "\" | escape-seq ;
escape-seq     = "\" , any-char ;     (* e.g. \" \\ \n - adjust as needed *)

(* ===== Word taxonomy ===== *)

word       = keyword | token | identifier | call | string-literal ;

keyword         = rooted-keyword | nested-keyword ;
rooted-keyword  = "fun" | "include" ;
nested-keyword  = "var" | "loop" | "then" ;

token      = "::" | "end" | ";" | "(" | ")" | "->" ;

identifier = name ;
call       = name ;

(* ===== Type annotations ===== *)

type-check   = stack-check | proc-check ;
type-name    = identifier ;

stack-check  = "(" , { type-name } , ")" ;                         (* (t1 t2 t3) *)
proc-check   = "(" , { type-name } , "->" , { type-name } , ")" ;  (* (in1 in2 -> out1 out2) *)

(* ===== Program structure ===== *)

program           = { root-definition } ;

root-definition   = fun-definition
                   | include-definition
                   | other-root-definition ;

fun-definition    = [ type-check ] ,
                    "fun" , identifier , { arg } , "::" ,
                    { body-item } ;

arg               = identifier ;

body-item         = var-definition
                   | loop-definition
                   | then-definition
                   | type-check
                   | string-literal
                   | call ;

var-definition    = "var" , identifier ;

loop-definition   = "loop" , { body-item } , end-token ;
then-definition   = "then" , { body-item } , end-token ;

end-token         = "end" | ";" ;

include-definition     = "include" , { word - rooted-keyword } ;
other-root-definition   = rooted-keyword , { word - rooted-keyword } ;
```

fun echo msg ::
	msg println
	msg println

"Hi!" echo
4 echo
