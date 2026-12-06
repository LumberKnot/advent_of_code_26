# Yet Another Year of Solving

Trying out `rust`

:star::star::star::star::star:

# Days

## December 5th

Only count new occurrences

## December 4th

First star I solved with some insane bit shifting, seconds star was simpler. I fold and check possibility with one hot encoded colours.

## December 3rd

First star was trivial, for each tree, you set is as the top left corner and check if with increasing $\Delta$ you find trees at the corners $(\Delta,0)$, $(0,\Delta)$, $(\Delta,\Delta)$ if you call the start tree (0,0).

In the second star I used dot product knowing that all sides have to be equal and perpendicular

## December 2nd

Not the most efficient solution, but the solution I came up with first

## December 1st

Trivial to solve using commands so I did.

```shell
# First star
sort inputs/1.txt | uniq -c | sort -rn | head -n 3
# Second star
sort inputs/1.txt | uniq -c | sort -n | head -n 3
```
