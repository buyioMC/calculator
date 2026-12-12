# Description
A simple calculator written in rust.
# Compiling & Running
```shell
rustc main.rs
./main # Run directly
rlwrap ./main # Run with move, history, etc., need readline
```

# Example (inside this program)
## Basic computation
```text
> (1+2*3-4/5)*2
12.4
```
## Constants
```text
> pi
3.141592653589793
> e
2.718281828459045
> 
```
## Variables
Assignment is also an expression, so you can perform chained assignments.
```text
> a=b=c=1
1
> a
1
> b
1
> c
1
```
If an existing value is assigned a new value, the program will warn.
```text
> a=1
1
> a=2
Warning: Overwrite old value: 1
2
```
## Functions
Since the trigonometric functions in rust is in radians, we use `rad()` to wrap degrees.
Minor errors may arise during calculations; do not be alarmed if some results appear incorrect.
```text
> sin(rad(30))
0.49999999999999994
```
