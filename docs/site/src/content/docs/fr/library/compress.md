---
title: compress et zip
description: Compresser des octets avec gzip, lire et écrire des archives zip.
sidebar:
  order: 21
---

```kova
import compress
import zip
```

Ces modules travaillent sur des [octets](/fr/library/list/), un `List<Int>`. Vers un fichier,
`files.read_bytes` et `files.write_bytes` ; un texte devient des octets avec `s.to_bytes`.

```kova
import compress
import zip

fn main {
    let data: List<Int> := "les mêmes mots encore ".repeat(100).to_bytes
    let packed: List<Int> := compress.gzip(data)
    print(packed.length < data.length)
    print(compress.gunzip(packed) = data)

    let note: zip.Entry := zip.Entry { name := "docs/note.txt", data := "bonjour".to_bytes }
    let archive: List<Int> := zip.pack([note])
    for e in zip.unpack(archive) else [] {
        print("{e.name}: {e.data.to_text else "?"}")
    }
}
```

```text
true
true
docs/note.txt: bonjour
```

| Fonction | Ce qu'elle fait |
| --- | --- |
| `compress.gzip(data) -> List<Int>` | les octets compressés au format gzip, que `gzip` et tous les autres outils lisent. |
| `compress.gunzip(data) -> List<Int>?` | les octets d'origine ; `none` si ce n'est pas du gzip, si c'est abîmé, ou si ça donne [trop d'octets](#combien-est-décompressé). |
| `zip.pack(entries: List<zip.Entry>) -> List<Int>` | une archive zip. |
| `zip.unpack(data) -> List<zip.Entry>?` | ses entrées ; `none` si ce n'est pas une archive, si elle est abîmée, ou si ses entrées donnent ensemble [trop d'octets](#combien-est-décompressé). |

Un `zip.Entry` contient `name`, le chemin dans l'archive, et `data`.

Dessous, trois méthodes marchent sur n'importe quels octets :

| Méthode | Ce qu'elle donne |
| --- | --- |
| `data.deflate -> List<Int>` | les octets compressés avec DEFLATE, sans l'enveloppe de gzip. |
| `data.inflate -> List<Int>?` | les octets d'origine ; `none` si ce n'est pas du DEFLATE, ou si ça donne [trop d'octets](#combien-est-décompressé). |
| `data.crc32 -> Int` | la somme de contrôle CRC-32. |

## Combien est décompressé

Un fichier de 1 Mo peut donner 1 Go une fois décompressé, et quelqu'un peut t'en envoyer un exprès
pour remplir la mémoire. La décompression s'arrête donc à 256 Mo et donne `none`. `at_most(…)`
choisit une autre limite, en octets :

| Écrit | Accepte |
| --- | --- |
| `compress.gunzip(data) at_most(1000000000)` | 1 Go |
| `zip.unpack(data) at_most(5000000)` | 5 Mo pour toutes les entrées ensemble |
| `data.inflate at_most(65536)` | 64 Ko |

Kova compresse à peu près aussi serré que `gzip -9`. Tout ce que les autres outils compressent, Kova
le lit.
