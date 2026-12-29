[WebGPU Best Practices](https://toji.dev/webgpu-best-practices/): [Group](/group) of texts for a human who already uses WebGPU and wants to use it well.

1. [kit](/kit): [Order](https://toji.dev/webgpu-best-practices/bind-groups.html#group-indices-matter) that puts what changes least often into the first group.
2. [kit](/kit): [Group](https://toji.dev/webgpu-best-practices/bind-groups.html#bind-group-reuse) that several pipelines share if they agree on its form.
3. [label](/label): [Label](https://toji.dev/webgpu-best-practices/error-handling.html#labels-in-error-messages) that a message shows for every thing in the row that led to a mistake.
4. [staging](/staging): [Queue](https://toji.dev/webgpu-best-practices/buffer-uploads.html#when-in-doubt-writebuffer) as the first choice for every copy because the browser can make it fast.
5. [staging](/staging): [Memory](https://toji.dev/webgpu-best-practices/buffer-uploads.html#buffers-that-are-written-once-and-never-change) at the start for values that never change again.
6. [staging](/staging): [Row](https://toji.dev/webgpu-best-practices/buffer-uploads.html#buffers-that-are-written-to-frequently) of used buffers that wait for their next turn.
