# Vibe Conversation Extractor - Complete Toolkit

Complete toolkit cho CSA để extract conversation content từ HTML và chuyển đổi sang AIL format cho HKT-lite RDA.

## 🎯 Mục tiêu

CSA đọc tài liệu tại `T:\docs\rda\hkt-lite/*` và biên soạn các tài liệu update cho HKT lite RDA tại `t:/hace/.know/rda/hkt-lite/x/<actor>/{suggest, draft, refine, protocol, insight, update, ..}`

## 📁 Files trong toolkit

```
t:/hace/.know/rda/hkt-lite/x/vibe-extractor/
├── vibe-extract-conversation.py      # Main Python extractor
├── vibe-launcher.py                  # Cross-platform launcher
├── vibe-config.py                    # Python configuration
├── vibe-extract-conversation.sh      # Bash version (Linux/macOS)
├── vibe-extract-conversation.ps1     # PowerShell version (Windows)
├── vibe-config.sh                    # Bash configuration
├── README.md                         # Bash/PowerShell docs
├── README-PYTHON.md                  # Python docs
└── test-conversation.html           # Sample test file
```

## 🚀 Quick Start

### Option 1: Python (Recommended - Cross-platform)
```bash
# Cơ bản
py vibe-launcher.py conversation.html

# Với custom output
py vibe-launcher.py conversation.html ./my-output

# Test với sample
py vibe-launcher.py test-conversation.html ./test-results
```

### Option 2: Direct Python
```bash
# Direct Python execution
py vibe-extract-conversation.py conversation.html

# Với options
py vibe-extract-conversation.py conversation.html ./output --actor-path x/my-extractor
```

### Option 3: Platform-specific
```bash
# Windows PowerShell
.\vibe-extract-conversation.ps1 -InputFile conversation.html -OutputDir ./output

# Linux/macOS Bash
./vibe-extract-conversation.sh conversation.html ./output
```

## 📊 Output Structure

Mỗi extraction tạo 4 files trong `t:/hace/.know/rda/hkt-lite/x/vibe-extractor/<date>/`:

```
20260301/
├── <title>-<hash>.ail              # File chính với conversation
├── <title>-<hash>-draft.ail        # Version để edit
├── <title>-<hash>-protocol.ail     # Processing workflow
└── <title>-<hash>-insight.ail      # Knowledge analysis template
```

## 🎯 HKT-lite Integration

Tool được thiết kế cho HKT-lite RDA workflow:

### Actor Topology
```
CSA (Human Intent) 
  ↓
CRD (Alliance Runtime Environment)
  ↓  
A3 (HKT-lite RDA - Knowledge Artifact Engine)
```

### Output Location
- **Primary**: `t:/hace/.know/rda/hkt-lite/x/vibe-extractor/<date>/`
- **Format**: AIL (Alliance Intent Language) v1.0
- **Space**: HA (Hace Device)
- **Actor**: vibe-extractor

### Workflow Integration
1. **Extract** → Extract conversation from HTML
2. **Process** → Convert to AIL format
3. **Store** → Save to HKT-lite storage
4. **Index** → Index cho search/retrieval
5. **Use** → Sử dụng cho knowledge tasks

## 🔧 Advanced Usage

### Multiple Files
```bash
# Process multiple HTML files
for file in *.html; do
    py vibe-launcher.py "$file" ./batch-output
done
```

### Custom Configuration
```python
# Edit vibe-config.py để customize:
HKT_LITE_SPACE = "HA"
HKT_LITE_ACTOR = "vibe-extractor"
MIN_EXTRACTED_MESSAGES = 3
MAX_EXTRACTED_MESSAGES = 500
```

### Dependencies (Optional)
```bash
# Install BeautifulSoup cho better parsing
py -m pip install beautifulsoup4 lxml

# Hoặc dùng launcher
py vibe-launcher.py --install-deps
```

## 📈 Performance

| Method | Speed | Accuracy | Dependencies |
|--------|-------|----------|--------------|
| Python + BS4 | Fast | High | beautifulsoup4 |
| Python + Regex | Fast | Medium | None |
| Bash | Medium | Medium | grep, sed, awk |
| PowerShell | Medium | Medium | Built-in |

## 🧪 Testing

### Quick Test
```bash
# Tạo test file
echo '<html><title>Test</title><body><div class="message">Hello HKT-lite</div></body></html>' > test.html

# Run extraction
py vibe-launcher.py test.html ./quick-test

# Check results
ls -la ./quick-test/x/vibe-extractor/*/
```

### Sample Test
```bash
# Dùng sample file có sẵn
py vibe-launcher.py test-conversation.html ./sample-test
```

## 🔍 Troubleshooting

### BeautifulSoup not available
```
[WARNING] BeautifulSoup not available, using regex parsing
```
→ Tool vẫn hoạt động với regex fallback

### No conversation content
```
[WARNING] No conversation content found, extracting raw text
```
→ Tool sẽ extract raw text và format appropriately

### Permission issues (Linux/macOS)
```bash
chmod +x *.sh
```

### Python not found
```bash
# Windows
py --version

# Linux/macOS  
python3 --version
```

## 📚 Examples

### Extract từ ChatGPT HTML
```bash
py vibe-launcher.py chatgpt-export.html ./chatgpt-output
```

### Extract từ Claude conversation
```bash
py vibe-launcher.py claude-conversation.html ./claude-output
```

### Batch processing
```bash
# Process all HTML files in directory
for file in T:/docs/rda/hkt-lite/*.html; do
    py vibe-launcher.py "$file" ./hkt-lite-extracted
done
```

## 🎨 AIL Output Format

```yaml
---
header:
  id: SMF://hkt-lite.conversation.extracted.v1
  intent: EXTRACT_CONVERSATION
  status: PROCESSED
  locale: vi-85
  version: "1.0.0"
  authority: VIBE_EXTRACTOR
  created: "2026-03-01T12:00:00Z"
  source_file: "conversation.html"
  source_hash: "a1b2c3d4"
  extractor_version: "1.0.0"
  tags: [conversation, extracted, hkt-lite, vibe]
---

# Conversation: Sample Title
## Extracted from ChatGPT/HTML source

## Extracted Content
- User message 1
- Assistant response 1
- User message 2
- Assistant response 2

---

## Metadata
### Extraction Info
- **Source File**: conversation.html
- **Extraction Time**: 2026-03-01T12:00:00Z
- **File Hash**: a1b2c3d4
- **Extraction Method**: beautifulsoup

### HKT-lite Integration
- **Target Space**: HA (Hace Device)
- **Storage Format**: AIL (Alliance Intent Language)
- **RDA Compatibility**: HKT-lite v1.0+
```

## 🚀 Next Steps

1. **CSA** chạy extraction trên `T:/docs/rda/hkt-lite/*`
2. **Review** output files trong `t:/hace/.know/rda/hkt-lite/x/vibe-extractor/`
3. **Edit** các `-draft.ail` files nếu cần
4. **Follow** protocol trong `-protocol.ail` files
5. **Generate insights** từ `-insight.ail` templates
6. **Integrate** với HKT-lite storage engine

---

**Ready to extract conversations for HKT-lite RDA!** 🎯