---
title: compress and zip
description: Packing bytes with gzip, reading and writing zip archives.
sidebar:
  order: 21
---

```kova
import compress
import zip
```

These work on [bytes](/library/list/), a `List<Int>`. To a file, `files.read_bytes` and
`files.write_bytes`; a text becomes bytes with `s.to_bytes`.

```kova
import compress
import zip

fn main {
    let data: List<Int> := "the same words again ".repeat(100).to_bytes
    let packed: List<Int> := compress.gzip(data)
    print(packed.length < data.length)
    print(compress.gunzip(packed) = data)

    let note: zip.Entry := zip.Entry { name := "docs/note.txt", data := "hello".to_bytes }
    let archive: List<Int> := zip.pack([note])
    for e in zip.unpack(archive) else [] {
        print("{e.name}: {e.data.to_text else "?"}")
    }
}
```

```text
true
true
docs/note.txt: hello
```

| Function | What it does |
| --- | --- |
| `compress.gzip(data) -> List<Int>` | the bytes packed in the gzip format, which `gzip` and every other tool read. |
| `compress.gunzip(data) -> List<Int>?` | the bytes back; `none` if it is not gzip data, it was damaged, or it gives [too much](#how-much-is-unpacked). |
| `zip.pack(entries: List<zip.Entry>) -> List<Int>` | a zip archive. |
| `zip.unpack(data) -> List<zip.Entry>?` | its entries; `none` if it is not an archive, it was damaged, or its entries give [too much](#how-much-is-unpacked) together. |

A `zip.Entry` holds `name`, the path inside the archive, and `data`.

Under them, three methods work on any bytes:

| Method | What it gives |
| --- | --- |
| `data.deflate -> List<Int>` | the bytes packed with DEFLATE, without gzip's envelope. |
| `data.inflate -> List<Int>?` | the bytes back; `none` if they are not DEFLATE data, or they give [too much](#how-much-is-unpacked). |
| `data.crc32 -> Int` | the CRC-32 checksum. |

## How much is unpacked

A file of 1 MB may unpack to 1 GB, and someone may send you one on purpose to fill the memory. So
unpacking stops at 256 MB and gives `none`. `at_most(…)` chooses another limit, in bytes:

| Written | Accepts |
| --- | --- |
| `compress.gunzip(data) at_most(1000000000)` | 1 GB |
| `zip.unpack(data) at_most(5000000)` | 5 MB for all the entries together |
| `data.inflate at_most(65536)` | 64 KB |

Kova packs about as tightly as `gzip -9`. Everything other tools pack, Kova reads.
