[WebGPU](https://www.w3.org/TR/webgpu/): [Interface](/interface) through which a program gives work to the graphics processor of any maker.

1. [adapter](/adapter): [Adapter](https://www.w3.org/TR/webgpu/#adapters) for each graphics processor that a program may use.
2. [agenda](/agenda): [Row](https://www.w3.org/TR/webgpu/#command-buffers) of commands that a program can hand in only once.
3. [batch](/batch): [Number](https://www.w3.org/TR/webgpu/#dom-gpucomputepassencoder-dispatchworkgroupsindirect) of groups that a device writes itself for the next start.
4. [buffer](/buffer): [Row](https://www.w3.org/TR/webgpu/#buffer-usage) of bytes whose size and uses are fixed from the start.
5. [Step](https://www.w3.org/TR/webgpu/#buffer-mapping) after which the host can read a [buffer](/buffer) and the device cannot use it.
6. [canvas](/canvas): [Part](https://www.w3.org/TR/webgpu/#canvas-rendering) of a page that hands a new texture to each new picture.
7. [device](/device): [Thing](https://www.w3.org/TR/webgpu/#devices) that owns every buffer and every pipeline that a program makes.
8. [Event](https://www.w3.org/TR/webgpu/#dom-gpudevice-lost) in which a program loses its [device](/device) and everything in it.
9. [Place](https://www.w3.org/TR/webgpu/#programming-model-timelines) where the [host](/host) prepares commands while the device has a time of its own.
10. [kit](/kit): [Group](https://www.w3.org/TR/webgpu/#gpubindgroup) of resources that has to fit the layout of a pipeline.
11. [label](/label): [Text](https://www.w3.org/TR/webgpu/#dom-gpuobjectbase-label) that nearly everything can carry so that a message can name it.
12. [limit](/limit): [Number](https://www.w3.org/TR/webgpu/#limits) that a program asks for and that every adapter has to reach at least.
13. [module](/module): [Text](https://www.w3.org/TR/webgpu/#shader-modules) that a device checks before a pipeline can use it.
14. [pass](/pass): [Part](https://www.w3.org/TR/webgpu/#compute-passes) in which all commands calculate.
15. [pass](/pass): [Part](https://www.w3.org/TR/webgpu/#render-passes) in which all commands draw.
16. [pipeline](/pipeline): [Row](https://www.w3.org/TR/webgpu/#pipelines) of steps that a program chooses with one command.
17. [queue](/queue): [Place](https://www.w3.org/TR/webgpu/#queues) where commands begin to have an effect.
18. [recorder](/recorder): [Thing](https://www.w3.org/TR/webgpu/#command-encoding) that writes commands down while nothing happens on the device.
19. [sampler](/sampler): [Rule](https://www.w3.org/TR/webgpu/#samplers) for mixing neighbors and for what lies beyond the edge.
20. [sandbox](/sandbox): [Rule](https://www.w3.org/TR/webgpu/#security-uninitialized) that a program may never see memory that it did not fill.
21. [staging](/staging): [Memory](https://www.w3.org/TR/webgpu/#dom-gpubufferdescriptor-mappedatcreation) that the host fills before a new buffer begins its work.
22. [staging](/staging): [Step](https://www.w3.org/TR/webgpu/#dom-gpuqueue-writebuffer) that copies values through the queue without another buffer.
23. [texture](/texture): [Group](https://www.w3.org/TR/webgpu/#textures) of values that a shader can read as a picture.
