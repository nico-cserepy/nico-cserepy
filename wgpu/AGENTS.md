↑ [part](/part)  
↑ [group](/group)  
↑ [row](/row)  
↑ [text](/text)  
↑ [program](/program)  
**wgpu**

[wgpu](https://wgpu.rs) is a Rust [program](/program) that lets other programs use WebGPU with or without a browser.

1. Outside a browser, wgpu can reach the graphics [processor](/processor) through an [interface](https://wgpu.rs#:~:text=run%20natively%20on%20Vulkan) such as Vulkan, Metal or Direct3D.
2. When wgpu sends a [shader](/shader) to a browser's WebGPU interface, the [text](https://docs.rs/wgpu/latest/wgpu/enum.ShaderSource.html#:~:text=only%20WGSL%20source%20code%20strings%20are%20accepted) of that shader must be in WGSL.
