## Syntax
Each bunch of characters together separated by whitespace is a "word" a program is a bunch of words 

words have 3 types:
- keyword -> begin definitions.
- - rooted -> top level -> fun, include
- - nested -> part of function bodies -> var, loop
- token -> a static word interepreted by a keyword -> ::
- identifier -> a dynamic word used to pass a name to a keyword -> (function name)
- call -> statements/expressions

ACTION item in function

TODO: ebnf

## Semantics

Apart from call stack, there is a data stack holding usize slots for all values. (type sized will only be used for structs/globals)

```
include
linkin
fun
var
val
then
else
each
loop
type + impl
kind/poly/role/pact/spec/prot(protocol)
"string"
( Type -> Type )
[ 1 2 3 ]
```

`<<` drop
`>>` copy
`<>` swap

std lib defines an `init` function, that should call `main` and define and pass all ambients vals to it

`include` looks in local dir first, then into set pkg dir/integrated

(str -> int) atoi
(str ->) print

Every fun can exist only once, they can be fully staticlly infered (EXCEPT
If it is a function that uses a KIND(trait), then it is type checked and stored for later generation.
When it is used, check that inputs are the right KIND, and then clone that stored to new and replace all calls correctly.

Kind name () fun f () fun g
impl is part of type block

impl is a block inside of new struct def (type)

Printer* 

`go` will also be useful
