# λ-rs

`lambda-rs` is a personal side project to explore and learn [untyped lambda calculus](https://en.wikipedia.org/wiki/Lambda_calculus).

## Applying with De Bruijn index

We need to be careful with the De Bruijn index when binding change.

for this case:

    /x.(/y.x y) z  ->  /x.x z
           2              1

look how the idx of x from 2 become 1

and for this case:

    /x.(/y./z.y z) x  ->  /x.(/z.x z)
                   1             2

looks how the idx of x from 1 become 2
