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
