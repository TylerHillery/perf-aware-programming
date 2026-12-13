# Performance-Aware Programming scratchpad

Code for following along to [Performance-Aware Programming Series by Casey Muratori](https://www.computerenhance.com/p/table-of-contents).

## Throwaway programs

Create `scratch/anything.c` with its own `main`.

```sh
mise exec -- make run PROGRAM=anything
mise exec -- make debug PROGRAM=anything
mise exec -- make run-release PROGRAM=anything
mise exec -- make debug-release PROGRAM=anything
mise exec -- make asm PROGRAM=anything
mise exec -- make run-sanitize PROGRAM=anything
```

Add `ARGS="..."` to pass arguments. Outputs stay in `build/`.