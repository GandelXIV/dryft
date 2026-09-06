# Why concatenative?
I am big fan of languages with simple syntaxes, because they are more elegant and easier to learn, parse and metaprogram. I chose concatenative specifically because of how natural it looks. To me, programming is fundamentally about designing systems with data flowing in complex ways, and forth-style is much better suitied for this than the general way its done in most modern languages.
To provide an example of what I mean, I will illustrate using a common problem in modern languages, where an object has to go through a series of transformations.
1. One way to do so would be to stack a bunch of functions on top of each other, which is quite hard to read

```
meal = serve(mash(boil(peel(potato),10)))
```

2. The other is to split the code into multiple read-and-assign statements, which itself is verbose and uncomfortable to write

```
pure = peel(potato)
cooked = boil(pure, 10)
meal = mash(cooked)
meal = serve(meal)
```

The above code is simply much more elegant in a concatenative style

```
potato peel 10 boil mash serve
```

Concatenative syntax eliminates the need for many complex features like `(brackets)` => no need for operator precedence rules, which suck always and are never consistent.

# Why linear types?

# Ambient Parameters
A function can have the signature of: `(*Printer)`. This means that it will climb the stack until it finds a `Printer`, which it will then use. This way we can do dependency injection by scope for resources like IO, allocation or error handling. 
