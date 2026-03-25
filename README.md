# TASK 14: Finding the Chocolate Easter Eggs

## TASK TEXT

You have invited neighbours and family kids for an easter party. Together with other adults
you have hidden many chocolate easter eggs in the garden. On Saturday morning, the fun started.
There are N children, and they all run around looking for the chocolate eggs. In the afternoon,
all of them gather in your house, and you do not want to make them unhappy, so you ask them,
one by one, how many eggs they have found. You want to give each of the kids extra chocolate eggs,
such that they will get in total as much as the child that found the most eggs in the garden.

How many eggs do you need to buy extra?

The entry to the puzzle is a file with a name, followed by a surname, followed by a single integer per line indicating how many eggs that particular child has found. The name+surname are unique.
The number is a base-10 integer, no larger than 255.

## TASK AA - How i would solve this task

To solve the task, read each input line and extract the number of eggs, ignoring the names. While reading, keep track of the total number of eggs, the number of children, and the maximum number of eggs found. After processing all input, compute the result using 'n * max_eggs - total', which gives the number of extra eggs needed. Finally, print the result.

I would write something like this: 

``` 
total = 0
max_eggs = 0
n = 0

for each line in stdin:
    parse name, surname, eggs
    total += eggs
    max_eggs = max(max_eggs, eggs)
    n += 1

extra = n * max_eggs - total
print(extra)
```

## Task D - Compare all solutions

All three solutions solve the problem in a similar way, but they are written differently. The point-free Haskell version uses separate functions, while the other Haskell version puts everything in one block. The Rust version does everything in one chain.

For parsing input, the point-free Haskell is the most flexible because it can handle names with many parts. The other Haskell version assumes there are only two name parts, and Rust ignores names completely and only keeps the numbers.

All solutions are efficient and run in linear time.

The point-free Haskell style is more “advanced” and harder to read, while the imperative Haskell is easier to understand. The Rust code is clean and safe, which is typical for Rust.

The biggest difference is error handling. Both Haskell versions can crash if the input is wrong, while Rust checks for errors and handles them properly.

## TASK E - AI's evaluation (CLAUDE.AI)

### Claude's verdict:

main.rs is clearly the best on every practical performance axis. It wins on cache locality, allocation volume, integer parsing speed, SIMD vectorisation potential, and has zero runtime overhead. The two Haskell solutions are comparable to each other, but easter__1_.hs (point-free) is actually slightly worse than easter.hs despite looking more idiomatic — the unwords (init ws) call does unnecessary work and allocations for data that is immediately thrown away.

### My findings:

The Rust solution has the lowest runtime overhead. It uses efficient parsing with no extra allocations, stores data in a compact Vec<u32>, and runs without garbage collection. Its operations are cache friendly and compiled to fast machine code, though it reads the whole file into memory at once.

Both Haskell solutions have higher overhead. They rely on String and read, which are slower and create extra allocations. They also use lazy linked lists, which are less cache efficient and keep unnecessary data in memory. The point free version adds extra overhead by rebuilding strings with init, last, and unwords.

Overall, Rust is the most efficient, while both Haskell versions introduce additional runtime and memory costs due to their data structures and lazy evaluation.

## How to run:

#### Compile with max optimizations
rustc -O easter_eggs.rs -o easter_eggs

#### Run with your input file
./easter_eggs < input.txt
```

**How it works:**

The math is simple: `extra = max * N - sum`, because every child needs to be topped up to `max`, so the total eggs needed is `max × N`, and you already have `sum`, so the difference is what you buy.

**Performance choices:**
- Reads all of stdin in one syscall (`read_to_end`) instead of line-by-line
- Splits on `\n` bytes directly — no UTF-8 validation, no allocations
- Manual digit parsing instead of `str::parse` — avoids bounds checks and `Result` overhead
- `BufWriter` on stdout for a fast single write at the end
- No `HashMap` or name storage needed — names are ignored entirely since they're only used for uniqueness (guaranteed by the problem), and we only care about the numbers

**Example input (`input.txt`):**
```
Alice Smith 5
Bob Jones 12
Clara Brown 8