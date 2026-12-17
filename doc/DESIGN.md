# Why linear types?

# Ambient Parameters
A function can have the signature of: `(*Printer)`. This means that it will climb the stack until it finds a `Printer`, which it will then use. This way we can do dependency injection by scope for resources like IO, allocation or error handling. 
