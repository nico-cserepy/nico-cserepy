[Apache Arrow](https://arrow.apache.org/docs/format/Columnar.html)  
    [Spec](/spec) for columns in memory that many programs can share without a translation

[column](/column)  
    [Row](https://arrow.apache.org/docs/format/Columnar.html#variable-size-binary-layout) of starts beside one row of bytes so that texts of any length fit into columns

[memory](/memory)  
    [Number](https://arrow.apache.org/docs/format/Columnar.html#buffer-alignment-and-padding) of 64 bytes as the best step between the starts of two columns

[name](/name)  
    [Column](https://arrow.apache.org/docs/format/Columnar.html#dictionary-encoded-layout) of numbers that point into a second column with each different value once

[value](/value)  
    [Row](https://arrow.apache.org/docs/format/Columnar.html#validity-bitmaps) of bits that says which values are missing
