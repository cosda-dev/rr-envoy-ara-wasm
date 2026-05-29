# Vibe Conversation Extractor - Python Version

Python version của Vibe Conversation Extractor cho HKT-lite RDA. Tool này extract nội dung conversation từ HTML files và chuyển đổi sang định dạng AIL.

## 🚀 Tính năng

- **Multi-platform support**: Chạy trên Windows, Linux, macOS với Python 3.7+
- **Flexible HTML parsing**: Hỗ trợ cả BeautifulSoup và regex parsing
- **AIL compliance**: Tạo output đúng chuẩn AIL v3.1.8
- **Multiple extraction methods**: ChatGPT, Claude, HTML conversation patterns
- **HKT-lite integration**: Tích hợp với RDA workflow

## 📋 Yêu cầu

### Python Dependencies (tùy chọn)
```bash
pip install beautifulsoup4 lxml  # Optional, cho advanced HTML parsing
```

### Python Version
- Python 3.7 hoặc cao hơn
- `py` command available trong PATH

## 🔧 Cài đặt

1. Clone hoặc download script:
```bash
# Tạo thư mục cho tool
mkdir -p t:/hace/.know/rda/hkt-lite/x/vibe-extractor
cd t:/hace/.know/rda/hkt-lite/x/vibe-extractor
```

2. Download Python script:
```bash
# Script đã có sẵn trong thư mục
ls -la *.py
```

## 📖 Sử dụng

### Cơ bản
```bash
# Extract từ HTML file
py vibe-extract-conversation.py conversation.html

# Với output directory tùy chỉnh
py vibe-extract-conversation.py conversation.html ./my-extracted

# Với actor path tùy chỉnh
py vibe-extract-conversation.py conversation.html ./output --actor-path x/my-extractor
```

### Advanced usage
```bash
# Disable colored output
py vibe-extract-conversation.py conversation.html ./output --no-color

# Test với sample file
py vibe-extract-conversation.py test-conversation.html ./test-results
```

## 📊 Output Files

Tool tạo 4 files cho mỗi extraction:

1. **`<title>-<hash>.ail`** - File chính với conversation content
2. **`<title>-<hash>-draft.ail`** - Version để edit và refine
3. **`<title>-<hash>-protocol.ail`** - Processing protocol cho HKT-lite workflow
4. **`<title>-<hash>-insight.ail`** - Template cho knowledge insights

### Ví dụ output:
```yaml
---
header:
  id: SMF://hkt-lite.conversation.extracted.v1
  intent: EXTRACT_CONVERSATION
  status: PROCESSED
  locale: vi-85
  version: "1.0.0"
  authority: VIBE_EXTRACTOR
  created: "2026-03-01T08:05:40Z"
  source_file: "conversation.html"
  source_hash: "a7e7ba8c"
  extractor_version: "1.0.0"
  tags: [conversation, extracted, hkt-lite, vibe]
---

# Conversation: Test Conversation - HKT Integration
## Extracted from ChatGPT/HTML source

## Extracted Content
- How do I integrate HKT-lite with the existing ROS architecture?
- To integrate HKT-lite with ROS architecture, you need to follow these steps:
- What about the storage format?
- HKT-lite uses AIL (Alliance Intent Language) format for storage:
```

## 🎯 Extraction Methods

Tool sử dụng multiple extraction strategies:

1. **BeautifulSoup parsing** (nếu có): Tìm conversation blocks, message classes
2. **Regex patterns**: Extract từ HTML structure
3. **Raw text extraction**: Fallback khi không tìm thấy structure

### Supported formats:
- ChatGPT conversation exports
- Claude conversation exports  
- Generic HTML conversation patterns
- Raw text fallback

## 🔗 HKT-lite Integration

Tool được thiết kế cho HKT-lite RDA workflow:

- **Actor**: vibe-extractor (A3 topology)
- **Space**: HA (Hace Device)
- **Format**: AIL v1.0 compliant
- **Workflow**: Extract → Refine → Integrate → Process → Validate

### Directory structure:
```
t:/hace/.know/rda/hkt-lite/x/vibe-extractor/
├── <date>/
│   ├── <conversation>-<hash>.ail
│   ├── <conversation>-<hash>-draft.ail
│   ├── <conversation>-<hash>-protocol.ail
│   └── <conversation>-<hash>-insight.ail
```

## 🧪 Testing

### Quick test:
```bash
# Tạo test file
echo '<html><title>Test</title><body><div class="message">Hello world</div></body></html>' > test.html

# Run extraction
py vibe-extract-conversation.py test.html ./test-output

# Check results
ls -la ./test-output/x/vibe-extractor/*/
```

### Test với sample:
```bash
# Dùng sample file có sẵn
py vibe-extract-conversation.py test-conversation.html ./python-test-results
```

## 🔍 Troubleshooting

### BeautifulSoup not available
```
[WARNING] BeautifulSoup not available, using regex parsing
```
→ Tool vẫn hoạt động với regex fallback

### No conversation content found
```
[WARNING] No conversation content found, extracting raw text
```
→ Tool sẽ extract raw text và format appropriately

### File not found
```
[ERROR] Input file not found: file.html
```
→ Kiểm tra path và filename

## 📚 Dependencies

### Optional (recommended)
```bash
pip install beautifulsoup4 lxml
```

### Built-in modules
- `os`, `sys`, `re`, `hashlib`, `argparse`, `datetime`, `pathlib`, `typing`

## 🔄 Cross-platform compatibility

| Platform | Command | Status |
|----------|---------|--------|
| Windows | `py script.py` | ✅ Tested |
| Linux | `python3 script.py` | ✅ Ready |
| macOS | `python3 script.py` | ✅ Ready |

## 📈 Performance

- **Small files** (< 1MB): < 1 second
- **Medium files** (1-10MB): 1-5 seconds  
- **Large files** (> 10MB): 5-30 seconds

## 🔧 Configuration

Edit `vibe-config.py` để customize:
- Output formats
- Extraction patterns
- Validation rules
- HKT-lite settings

## 📞 Support

Tool này là một phần của HKT-lite RDA ecosystem. Được thiết kế để tích hợp với:
- HKT-lite storage engine
- AIL processing pipeline
- Knowledge base integration

---

**Note**: Tool này thay thế cho bash/PowerShell versions khi cần cross-platform compatibility hoặc Python integration.