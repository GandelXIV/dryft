# Build graph

```mermaid
flowchart TD
source[source.dry] --> frontend([frontend])
stdlib[stdlib.dry] --> frontend
frontend --> innerIR[inner IR]
innerIR --> backend([backend])
backend --> IR[outter IR/assembly]
IR --> assembler([assembler])
assembler --> obj1[object]
nativebind[native bindings] --> nativecompiler([native compiler ])
nativecompiler --> obj2[object]
obj1 --> linker([linker])
obj2 --> linker([linker])
linker --> executable[executable]
executable --> interpreter([interpreter])
```
