# Vibe Conversation Extractor

Tool bash để extract nội dung conversation từ HTML và chuyển đổi sang định dạng AIL cho HKT-lite RDA.

## Tính năng

- Extract conversation từ HTML files (ChatGPT, Claude, v.v.)
- Chuyển đổi sang định dạng AIL (Alliance Intent Language)
- Tạo multiple output files cho HKT-lite workflow
- Hỗ trợ actor-specific directory structure
- Tích hợp với HKT-lite RDA pipeline

## Cài đặt

```bash
chmod +x vibe-extract-conversation.sh
chmod +x vibe-config.sh
```

## Sử dụng

### Cơ bản
```bash
./vibe-extract-conversation.sh conversation.html
```

### Với output directory tùy chỉnh
```bash
./vibe-extract-conversation.sh conversation.html ./my-extracted
```

### Với file config
```bash
source vibe-config.sh
./vibe-extract-conversation.sh conversation.html
```

## Output Files

Tool sẽ tạo các file sau trong `t:/hace/.know/rda/hkt-lite/x/vibe-extractor/<date>/`:

1. **`<title>-<hash>.ail`** - File chính với conversation content
2. **`<title>-<hash>-draft.ail`** - Version để edit
3. **`<title>-<hash>-protocol.ail`** - Processing protocol cho HKT-lite
4. **`<title>-<hash>-insight.ail`** - Template cho knowledge insights

## Ví dụ Output

```yaml
---
header:
  id: SMF://hkt-lite.conversation.extracted.v1
  intent: EXTRACT_CONVERSATION
  status: PROCESSED
  locale: vi-85
  version: "1.0.0"
  authority: VIBE_EXTRACTOR
  created: "2025-03-01T12:00:00Z"
  source_file: "conversation.html"
  source_hash: "a1b2c3d4"
  extractor_version: "1.0.0"
  tags: [conversation, extracted, hkt-lite, vibe]
---

# Conversation: Sample Conversation Title
## Extracted from ChatGPT/HTML source

## Extracted Content
- User message 1
- Assistant response 1
- User message 2
- Assistant response 2
```

## Tích hợp HKT-lite

Output files được thiết kế để tích hợp với HKT-lite RDA:

- Tuân thủ AIL specification v1.0
- Compatible với HKT-lite storage format
- Hỗ trợ AFC (Artifact Content) references
- Ready cho indexing và search

## Dependencies

- `bash` (version 4.0+)
- `grep` với Perl regex support
- `sed` và `awk`
- `file` command
- `sha256sum`
- `lynx` (optional, cho text extraction)

## Troubleshooting

### Không tìm thấy conversation content
- Tool sẽ thử multiple extraction methods
- Nếu không tìm thấy, sẽ extract raw text
- Check log output để biết method được sử dụng

### File permission issues
```bash
chmod +x *.sh
```

### Missing dependencies
```bash
# Ubuntu/Debian
sudo apt-get install lynx

# macOS
brew install lynx
```

## Workflow Integration

Tool này là một phần của HKT-lite RDA workflow:

1. **Extract** → Vibe tool extract conversation
2. **Process** → HKT-lite process AIL files
3. **Store** → Lưu vào HKT-lite storage
4. **Index** → Index cho search/retrieval
5. **Use** → Sử dụng cho knowledge tasks

## Actor-specific Usage

Theo quy tắc CSA → CRD → A3 topology:

```bash
# CSA (Human) runs extraction
./vibe-extract-conversation.sh input.html

# Output goes to A3 (HKT-lite RDA) space
t:/hace/.know/rda/hkt-lite/x/vibe-extractor/
```