↑ [part](/part)  
↑ [group](/group)  
↑ [row](/row)  
↑ [text](/text)  
↑ [program](/program)  
↑ [shader](/shader)  
**vertex**  
↓ Latin [vertere](/vertere) “turning”

Here a vertex is a [shader](/shader) that calculates the position of one point before a picture is drawn.

1. [latin](/latin): [Vertere](/vertere) meant to turn, and a vertex was a whirlpool or the highest point.
2. The point is [part](/part) of the picture on a [canvas](/canvas), while the vertex shader calculates where the point belongs.
3. The WebGPU [interface](/interface) uses the [name](/name) vertex shader for the program that places the point.
4. A [pipeline](/pipeline) runs this [program](/program) before it fills in the picture between the points.
5. Each [invocation](/invocation) can request `vertex_index`, the [number](/number) of the point whose position it calculates.
6. A [buffer](/buffer) can supply a [group](/group) of values for each point.
