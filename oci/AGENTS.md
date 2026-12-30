↑ [part](/part)  
↑ [group](/group)  
**OCI**

[OCI](https://opencontainers.org) is an open [group](/group) that writes specs for packing, passing on and running programs.

1. Each descriptor gives the [hash](/hash) of some content and its size as a [number](https://github.com/opencontainers/image-spec/blob/main/descriptor.md#properties) of bytes.
2. An index in OCI names other objects by hash, as a [tree](/tree) in Git does, and each entry is a [link](https://github.com/opencontainers/image-spec/blob/main/image-index.md#image-index-property-descriptions) to one of them.
3. An annotation adds a [name](/name) and its [value](https://github.com/opencontainers/image-spec/blob/main/annotations.md#rules) to a manifest, an index or a descriptor.
4. The full names for title, date and source have a fixed [meaning](/meaning), so a [program](https://github.com/opencontainers/image-spec/blob/main/annotations.md#pre-defined-annotation-keys) that knows them can compare files.
