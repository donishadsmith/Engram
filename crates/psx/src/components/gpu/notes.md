# 9.4 Triangle Rasterization (Including Barycentric Coordinates)

Notes for myyself that are probably a bit unhinged now that I look at everything as a whole.

## 9.4.1 Introduction

- Triangle rasterization occurs after 3D triangles are projected to 2D space and occurs before final composition and shading.

- After 3D to 2D projections, the triangles have to be filled properly which entails interpolation of several vertex attributes such as depth, colour, texture coordinates of a vertex plus occlusion (points/ objects hidden behind closer points/objects)

- An important technique for software techniques to implement triangle rasterization is barycentric coordinates, used for smoothly interpolating attributes while accurately determining points within a triangle.

## 9.4.2 Triangle Setup and Coordinate Space

- In contex of PS1, GTE, the geometry transformation engine (Cop2) is responsible for fixed point maths and projecting 3D shaped to 2D projections such that a riangle can be defined by thre 2D points in space: (x0, y0), (x1, y1), (x2, y2)

## 9.4.3 Barycentric Coordinates

- Barycentric coordinates: some point in a triangle can be described as a weighted combination of three vertices

### Definition
- For triangle wieh vertices **A**, **B**, and **C**, a point **P** inside a triangle can be defined by:


$$
P = \alpha A + \beta B + \gamma C
$$

$$
\begin{gathered}
\text{with constraints:} \\ \\
\alpha + \beta + \gamma = 1 \\
0 \le \alpha, \beta, \gamma \le 1
\end{gathered}
$$

### Computing Barycentric Coordinates
- One can compute the **signed area** of sub-triangles using the edge function, which is defined as (Pineda, 1988):

$$
E(x,y) = (x-X) dY- (y-Y) dX 
$$

where:

$$
\begin{aligned}
E(x,y) &> 0 \text{ if } (x,y) \text{ is to the "right" side} \\
E(x,y) &= 0 \text{ if } (x,y) \text{ is exactly on the line} \\
E(x,y) &< 0 \text{ if } (x,y) \text{ is to the "left" side}
\end{aligned}
$$

Edge function:

```Rust
struct Vertex {
    x: f32,
    y: f32
}

/*
Essentially a and b are two vertices, the intent here is that the equation will be done three times (edge1, edge2, edge3), each edge composed of two vertices and the function determines if that point is wi: vertex_0: (x0, y0), vertex_1: (x1, y1), vertex_2: (x2, y2)
AP = (p.x - a.x,  p.y - a.y); AB = (b.x - a.x,  b.y - a.y) so distance relative to A to determine P relative to edge ab; for actual implementation return an i32

    let some_point = Vec {x: 5.0, y: 5.0};
    let weight_0 = edge_cross(vertex_1, vertex_2, some_point); // vertex_0's weight
    let weight_1 = edge_cross(vertex_2, vertex_0, some_point); // vertex_1's weight
    let weight_2 = edge_cross(vertex_0, vertex_1, some_point); // vertex_2's weight

    Also this is also essentially the area of a parallelogram, so this is 2x the area of triangle 
*/
fn edge_cross(a: Vertex, b: Vertex, p: Vertex) -> f32 {
    (p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x)
}
```

### Cross Product

Above is essentially a cross product:

$$
\begin{gathered}
\overrightarrow{AP} \times \overrightarrow{AB} \\
expands2: \\
AP.x * AB.y - AP.y * AB.x \\ \\
magnitude \\
|AP| |AB| sin \theta \\
|AP| = \sqrt{AP_x^2 + AP_y^2}
\end{gathered}
$$


Good reminder:

| Angle       | Adjacent (cos, dot)                                       | Opposite (sin, cross)                                    |
| ----------- | --------------------------------------------------------- | -------------------------------------------------------- |
| 0           | full length of $AP$                                       | 0                                                        |
| 90          | 0                                                         | full length of $AP$                                      |
| **Purpose** | $\text{distance along edge} = \vert AP \vert \cos \theta$ | $\text{distance from edge} = \vert AP \vert \sin \theta$ |

### Example 1 - Both Products Are Negative

```Rust
let a = (0.0,  0.0);
let b = (4.0, -1.0);
let p = (3.0, -2.0);
```

| Vector                | Horizontal change | Vertical change | Slope                        |
| --------------------- | ----------------- | --------------- | ---------------------------- |
| $\overrightarrow{AB}$ | $4$ right         | $1$ down        | $\frac{-1}{4} = -0.25$       |
| $\overrightarrow{AP}$ | $3$ right         | $2$ down        | $\frac{-2}{3} \approx -0.67$ |

Since $\overrightarrow{AP}$ slopes downward more steeply than $\overrightarrow{AB}$, the point $P$ lies right of the edge.

#### Using Signed Area

```Rust
let area = (p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x);
```

#### Visualization 1: Vertex A and B with point P

```Rust
let area = (p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x);
```

```
    A
   / \
  /   \P
 /     \
B-------C

_______________________________
(p.x - a.x) * (b.y - a.y)

|   A
|
|   ----P
|
B

Essentially forms rectangle
  (p.x - a.x) = width (positive)
    ------
    |    |
    |    |
    |    | (b.y - a.y) = height (negative)
    |    |
    ------

_______________________________
(p.y - a.y) * (b.x - a.x)

    A
        |
        P

B----

Essentially forms rectangle
  (b.x - a.x) = width (negative)
    ----
    |  | (p.y - a.y) = height (negative)
    ----

_______________________________
(p.x - a.x) * (b.y - a.y) - (p.y - a.y) * (b.x - a.x)

  (p.x - a.x) = width (positive)       (b.x - a.x) = width (negative)
    ------
    |    |                               ----
    |    | (b.y - a.y) = height     -    |  | (p.y - a.y) = height
    |    |   (negative)                  ----   (negative)
    |    |
    ------

  = (positive) * (negative) - (negative) * (negative)
  = (negative) - (positive)
  = (negative) + (negative)
  = negative

  Check: (3 * -4) - (-2 * -4) = -12 - 8 = -20


A -> B: edge_cross(a, b, p) = -20

A is the reference vertex, so we travel from A to B. P is on the left of the direction of travel, so the result is negative. (Page turned upside down, so that we are walking "up" the edge.)

       B
      /
 P   /
    /
   A

B -> A edge_cross(b, a, p) = +20

(p.x - b.x) * (a.y - b.y) - (p.y - b.y) * (a.x - b.x)

B is now the reference vertex, so we travel from B to A. P is on the right of the direction of travel, so the result is positive. (Page the normal way up.)

       A
      /
     /   P
    /
   B

Same line and same point, only the direction of travel changed, so only the sign changed. (y goes up here.)

Another perspective:

  A -> B (walking down)       B -> A (walking up)

       A  start                    A  end
      /                           /
     /   P                       /   P
    v                           /
   B  end                      B  start

  P is on your LEFT           P is on your RIGHT
  result: -20                 result: +20
                                          
  + + + + + /                   - - - - - /
  + + + + / -                   - - - - / +
  + + + / - -                   - - - / + +
  + + / - - -                   - - / + + +
  + / - - - -                   - / + + + +
  / - - - - -                   / + + + + +
```

#### Visualization 2: Vertex B and C with point P

```Rust
let area = (p.x - b.x) * (c.y - b.y) - (p.y - b.y) * (c.x - b.x);
```

```
    A
   / \
  /   \P
 /     \
B-------C

_______________________________
(p.x - b.x) * (c.y - b.y)

       P

B-------C

B and C are at the same height, so the rectangle is flat
  (p.x - b.x) = width (positive)
    -------   (c.y - b.y) = height (zero)

_______________________________
(p.y - b.y) * (c.x - b.x)

|      P
|
B-------C

Essentially forms rectangle
  (c.x - b.x) = width (positive)
    --------
    |      | (p.y - b.y) = height (positive)
    --------

_______________________________
(p.x - b.x) * (c.y - b.y) - (p.y - b.y) * (c.x - b.x)

  (p.x - b.x) = width (positive)       (c.x - b.x) = width (positive)
    -------  (c.y - b.y) = height   -    --------
             (zero)                      |      | (p.y - b.y) = height
                                         --------   (positive)

  = (positive) * (zero) - (positive) * (positive)
  = (zero) - (positive)
  = negative

  Check: (7 * 0) - (2 * 8) = 0 - 16 = -16
```

#### Visualization 3: Vertex C and A with point P

```Rust
let area = (p.x - c.x) * (a.y - c.y) - (p.y - c.y) * (a.x - c.x);
```

```
    A
   / \
  /   \P
 /     \
B-------C

_______________________________
(p.x - c.x) * (a.y - c.y)

    A   |
        |
       P|
        |
        C

Essentially forms rectangle
  (p.x - c.x) = width (negative)
    --
    ||
    || (a.y - c.y) = height (positive)
    ||
    --

_______________________________
(p.y - c.y) * (a.x - c.x)

    A

       P|
        |
    ----C

Essentially forms rectangle
  (a.x - c.x) = width (negative)
    ----
    |  | (p.y - c.y) = height (positive)
    ----

_______________________________
(p.x - c.x) * (a.y - c.y) - (p.y - c.y) * (a.x - c.x)

  (p.x - c.x) = width (negative)       (a.x - c.x) = width (negative)
    --
    ||                                   ----
    || (a.y - c.y) = height         -    |  | (p.y - c.y) = height
    ||   (positive)                      ----   (positive)
    --

  = (negative) * (positive) - (positive) * (negative)
  = (negative) - (negative)
  = (small negative) + (bigger positive)
  = positive

  Check: (-1 * 4) - (2 * -4) = -4 + 8 = 4

Both rectangles are negative, so the sign depends on which one is bigger.
```

#### Outcome of Testing if P is within triangle

Coordinates used (y goes up): `A(4,4)  B(0,0)  C(8,0)  P(7,2)`

| Edge | Result | Sign     |
|------|--------|----------|
| A->B  | -20    | negative |
| B->C  | -16    | negative |
| C->A  | +4     | positive |

- All three signs match: P is inside the triangle
- One sign differs: P is outside the triangle
- A result of 0: P is on the line through that edge

Here C->A differs, so P is outside, past the A-C edge.

### Inside Test and Swapping Corners

The point is determined to be inside a triangle if it sits below all three areas are negative or all are positive. One can force the all negative case to be positive by doing since the negative case would be v0 -> v1 -> v2 (counter clockwise) and swapping would be v0 -> v2 -> v1 (clockwise)

```Rust
/*
    Assume A is (0, 0), so equation can be reduced to (C here is the actuual triangle vertex not the point being tested):
    A, B, C: C.x * B.y - C.y * B.x
    A, C, B: B.x * C.y - B.y * C.x

    Effectively if C.x * B.y - C.y * B.x = 5 - 8 then B.x * C.y - B.y * C.x = 8 - 5

    so swapping b and c gets the area positive
*/
use std::mem::swap;

let mut area = edge_cross(a, b, c);
if area == 0 {
    return;
}

if area < 0 {
    swap(&mut b, &mut c);
    area = -area;
}

// Now can just do:
let weight_0 = edge_cross(b, c, some_point); // A's weight
let weight_1 = edge_cross(c, a, some_point); // B's weight
let weight_2 = edge_cross(a, b, some_point); // C's weight

if weight_0 >= 0 && weight_1 >= 0 && weight_2 >= 0  {
    // coloring using either gouraud or texture shading
}
```

## 9.4.4 Rasterization Loop

### Step 1 - Bounding Box

- First, create the bounding box to find the pixels to loop through:

```Rust
let (left, top) = self.drawing_area_start; // E3h
let (right, bottom) = self.drawing_area_end; // E4h

let min_x = vertex_0.x.min(vertex_1.x).min(vertex_2.x).max(left);
let max_x = vertex_0.x.max(vertex_1.x).max(vertex_2.x).min(right);
let min_y = vertex_0.y.min(vertex_1.y).min(vertex_2.y).max(top);
let max_y = vertex_0.y.max(vertex_1.y).max(vertex_2.y).min(bottom);
```

### Step 2 - Loop Through the Pixels

- Instead of using the full edge function on every pixel, work it out once for the first pixel, then add a fixed step for each move right or down:

```Rust
use std::mem::swap;

let (left, top) = self.drawing_area_start; // E3h
let (right, bottom) = self.drawing_area_end; // E4h

let min_x = vertex_0.x.min(vertex_1.x).min(vertex_2.x).max(left);
let max_x = vertex_0.x.max(vertex_1.x).max(vertex_2.x).min(right);
let min_y = vertex_0.y.min(vertex_1.y).min(vertex_2.y).max(top);
let max_y = vertex_0.y.max(vertex_1.y).max(vertex_2.y).min(bottom);

let mut area = edge_cross(a, b, c);
if area == 0 {
    return;
}

if area < 0 {
    swap(&mut vertex_1, &mut vertex_2);
    area = -area;
}

// weight_0 uses vertex_1 -> vertex_2
let (step_x0, step_y0) = (vertex_2.y - vertex_1.y, vertex_1.x - vertex_2.x);
// weight_1 uses vertex_2 -> vertex_0
let (step_x1, step_y1) = (vertex_0.y - vertex_2.y, vertex_2.x - vertex_0.x);
// weight_2 uses vertex_0 -> vertex_1
let (step_x2, step_y2) = (vertex_1.y - vertex_0.y, vertex_0.x - vertex_1.x);

// once per triangle: full formula at the first pixel (top-left of the box)
let start = Vertex { x: min_x, y: min_y };
let mut row_0 = edge_cross(vertex_1, vertex_2, start);
let mut row_1 = edge_cross(vertex_2, vertex_0, start);
let mut row_2 = edge_cross(vertex_0, vertex_1, start);

for y in min_y..=max_y {
    // start this row
    let (mut weight_0, mut weight_1, mut weight_2) = (row_0, row_1, row_2);

    for x in min_x..=max_x {
        if weight_0 >= 0 && weight_1 >= 0 && weight_2 >= 0 {
            // no z, no zBuffer check
            // final_color: flat color (texture uv), or blend the 3 corner colors (9.4.5; gouraud)
            framebuffer[(y * width + x) as usize] = final_color;
        }

        // move one pixel right
        weight_0 += step_x0;
        weight_1 += step_x1;
        weight_2 += step_x2;
    }

    // move one row down
    row_0 += step_y0;
    row_1 += step_y1;
    row_2 += step_y2;
}
```

#### Optimization
```
(p.x - v1.x) * (v2.y - v1.y)  -  (p.y - v1.y) * (v2.x - v1.x)
 ^^^            ^^^^^^^^^^^
 this goes up   so the result goes
 by 1           up by this much

hence

step_x0 = vertex_2.y - vertex_1.y;

same with step_y0
(p.x - v1.x) * (v2.y - v1.y)  -  (p.y - v1.y) * (v2.x - v1.x)
                                  ^^^            ^^^^^^^^^^^
                                 this goes up   so the result goes
                                 by 1           up by this much

hence

step_y0 = -(vertex_2.x - vertex_1.x)
        = vertex_1.x - vertex_2.x
```

### Step 3 - Write the Pixel to VRAM

- For PSX index = y * width + x; were width is 1024;

```
x: 0              640            1023
   --------------------------------- y: 0
   | image being   |   textures    |
   | shown         |               |
   |---------------|   palettes    |
   | image being   |               |
   | drawn         |               |
   --------------------------------- y: 511
```

- color for the pixel is:

```Rust
frame_buffer[y * 1024 + x] = color;
```

## 9.4.5 Interpolating Attributes

### Weights

- The color of a pixel within a triangle is determined by a weighted function, think of a triangle with some point P and the triangle is split into three smaller triangles: $\triangle{PCB}$, $\triangle{PCA}$, $\triangle{PAB}$ each with an area of 45, 45, 10, respectively.

```
     C
    /|\
   / | \
  /  P  \
 / /   \ \
A---------B
```
- Each vertex is associated with a color, the color of the pixel is determined by a weighted average where the closer the pixel is to a vertex the greater its color contribution:

$$
area = (vertex_2.x - vertex_0.x) * (vertex_1.y - vertex_0.y) - (vertex_2.y - vertex_0.y) * (vertex_1.x - vertex_0.x)
$$

### Gouraud Shading

- **Gouraud** shading is a weighted average of the vertices colors:

$$
\begin{aligned}
R &= \frac{weight_0 R_A + weight_1 R_B + weight_2 R_C}{area} \\
G &= \frac{weight_0 G_A + weight_1 G_B + weight_2 G_C}{area} \\
B &= \frac{weight_0 B_A + weight_1 B_B + weight_2 B_C}{area}
\end{aligned}
$$

Color contributions
```
Weights belong to the vertex opposite from an edge
weight of A = (p.x - b.x) * (c.y - b.y) - (p.y - b.y) * (c.x - b.x) (edge CB)

If A is equal to point P:
    P
   / \
  /   \
 /     \
B-------C

Then (p.x - b.x) * (c.y - b.y) - (p.y - b.y) * (c.x - b.x) is the full area and point P is simply the color of vertex A.

If instead point P is located on the edge of edge CB.
    A
   / \
  /   \
 /     \
B---P---C

Then point P only receives contributions from from vertices B and C.
```

### Textures

- **Textures** use the same weights on the UVs (a UV is an x, y position inside the texture: U is how far across, V is how far down; each vertex has its own UV), then look up the color there:

$$
\begin{aligned}
U &= \frac{weight_0 U_A + weight_1 U_B + weight_2 U_C}{area} \\
V &= \frac{weight_0 V_A + weight_1 V_B + weight_2 V_C}{area}
\end{aligned}
$$

Texture (UV) example
```Rust
let vertex_0_uv = (0, 0);
let vertex_1_uv = (50, 0);
let vertex_2_uv = (0, 50);

// assume the after computing the weighted average from the equation above
let weighted_average = (10, 10);

// the UV is relative to the texture page, so add where the page starts
let texture_page = (640, 0);
let color_in_vram_coordinate = (650, 10);
let color = frame_buffer[10 * 1024 + 650];
```

#### Minor crash out
Finally a system with derivable math used for rendering instead of having innumerable numbers of indirection, 2 modes, 3 rendering techniques, 6 backgrounds, character/screen blocks just to determine a color for a single pixel along with additional sprite nonsense all due to hardware design decisions.

## References
- [Graphics Programming Using the CPU Only, section 9.4](https://simplifycpp.org/books/Graphics_Programming_Using_the_CPU.pdf)
- [PSX-SPX: Graphics Processing Unit (GPU)](https://psx-spx.consoledev.net/graphicsprocessingunitgpu/)
- [A Parallel Algorithm for Polygon Rasterization](https://doi.org/10.1145/378456.378457) by Juan Pineda, SIGGRAPH Computer Graphics 22(4), 17-20, 1988 ([PDF](https://typeset.io/pdf/a-parallel-algorithm-for-polygon-rasterization-3viezh1tcl.pdf)) (the original edge function)
- [Triangle Rasterization by pikuma, Youtube Vid](https://www.youtube.com/watch?v=k5wtuKWmV48)
