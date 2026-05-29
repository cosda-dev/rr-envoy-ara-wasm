# Vibe Conversation Extractor for HKT-lite RDA (PowerShell Version)
# Extracts conversation content from HTML files and converts to AIL format
# Usage: .\vibe-extract-conversation.ps1 -InputFile <html_file> [-OutputDir <output_directory>]

param(
    [Parameter(Mandatory=$true)]
    [string]$InputFile,
    
    [Parameter(Mandatory=$false)]
    [string]$OutputDir = "./extracted"
)

# Color codes for output
$Colors = @{
    Blue = "Blue"
    Green = "Green"
    Yellow = "Yellow"
    Red = "Red"
}

function Write-Log {
    param([string]$Message)
    Write-Host "[VIBE] $Message" -ForegroundColor $Colors.Blue
}

function Write-Success {
    param([string]$Message)
    Write-Host "[SUCCESS] $Message" -ForegroundColor $Colors.Green
}

function Write-Warning {
    param([string]$Message)
    Write-Host "[WARNING] $Message" -ForegroundColor $Colors.Yellow
}

function Write-Error {
    param([string]$Message)
    Write-Host "[ERROR] $Message" -ForegroundColor $Colors.Red
}

function Get-FileHashShort {
    param([string]$FilePath)
    try {
        $hash = Get-FileHash -Path $FilePath -Algorithm SHA256
        return $hash.Hash.Substring(0, 8)
    }
    catch {
        return "unknown"
    }
}

function ConvertTo-SafeFileName {
    param([string]$Input)
    $safe = $Input -replace '[^a-zA-Z0-9]', '_'
    $safe = $safe.ToLower()
    if ($safe.Length -gt 30) {
        $safe = $safe.Substring(0, 30)
    }
    return $safe
}

function Extract-Conversation {
    param(
        [string]$InputFile,
        [string]$OutputDir
    )
    
    Write-Log "Extracting conversation from: $InputFile"
    
    # Create output directory if it doesn't exist
    if (!(Test-Path $OutputDir)) {
        New-Item -ItemType Directory -Path $OutputDir -Force | Out-Null
    }
    
    # Extract title and basic info
    $content = Get-Content $InputFile -Raw
    $title = "Untitled Conversation"
    
    # Try to extract title from HTML
    if ($content -match '<title>([^<]+)</title>') {
        $title = $matches[1].Trim()
    }
    
    $timestamp = Get-Date -Format "yyyy-MM-ddTHH:mm:ssZ"
    $fileHash = Get-FileHashShort -FilePath $InputFile
    
    # Generate output filename
    $safeTitle = ConvertTo-SafeFileName -Input $title
    $outputFile = Join-Path $OutputDir "$safeTitle-$fileHash.ail"
    
    Write-Log "Processing conversation: $title"
    
    # Start AIL header
    $ailHeader = @"
---
header:
  id: SMF://hkt-lite.conversation.extracted.v1
  intent: EXTRACT_CONVERSATION
  status: PROCESSED
  locale: vi-85
  version: "1.0.0"
  authority: VIBE_EXTRACTOR
  created: "$timestamp"
  source_file: "$(Split-Path $InputFile -Leaf)"
  source_hash: "$fileHash"
  extractor_version: "1.0.0"
  tags: [conversation, extracted, hkt-lite, vibe]
---

# Conversation: $title
## Extracted from ChatGPT/HTML source

"@
    
    # Extract conversation messages
    Write-Log "Extracting messages..."
    
    $extractedContent = ""
    
    # Method 1: Look for ChatGPT-style conversation blocks
    if ($content -match 'class="[^"]*message[^"]*"') {
        $messages = [regex]::Matches($content, '(?<=class="[^"]*message[^"]*">)([^<]+)(?=</)')
        foreach ($match in $messages) {
            $extractedContent += "- " + $match.Groups[1].Value.Trim() + "`n"
        }
    }
    # Method 2: Look for pre/code blocks
    elseif ($content -match '<pre[^>]*>') {
        $codeBlocks = [regex]::Matches($content, '(?<=<pre[^>]*>)([\s\S]*?)(?=</pre>)')
        foreach ($match in $codeBlocks) {
            $extractedContent += "    " + $match.Groups[1].Value.Trim() + "`n"
        }
    }
    # Method 3: Extract text content
    else {
        # Remove HTML tags
        $textContent = $content -replace '<[^>]+>', ''
        $lines = $textContent -split "`n" | Where-Object { $_.Trim() -ne '' }
        foreach ($line in $lines) {
            $extractedContent += "- " + $line.Trim() + "`n"
        }
    }
    
    if ($extractedContent.Trim() -ne '') {
        $ailHeader += "`n## Extracted Content`n`n"
        $ailHeader += $extractedContent
    }
    else {
        Write-Warning "No conversation content found, extracting raw text"
        $ailHeader += "`n## Raw Text Content`n`n"
        $textContent = $content -replace '<[^>]+>', ''
        $ailHeader += ($textContent -split "`n" | Select-Object -First 50 | ForEach-Object { "    " + $_.Trim() }) -join "`n"
    }
    
    # Add metadata section
    $fileInfo = Get-Item $InputFile
    $ailHeader += @"

---

## Metadata

### Extraction Info
- **Source File**: $(Split-Path $InputFile -Leaf)
- **Extraction Time**: $timestamp
- **File Hash**: $fileHash
- **Extraction Method**: HTML parsing + text extraction

### Content Statistics
- **Lines Processed**: $(($content -split "`n").Count)
- **Estimated Messages**: $(($extractedContent -split "`n" | Where-Object { $_ -match '^-' }).Count)
- **File Size**: "$([math]::Round($fileInfo.Length / 1KB, 2)) KB"

### HKT-lite Integration
- **Target Space**: HA (Hace Device)
- **Storage Format**: AIL (Alliance Intent Language)
- **Intended Use**: Knowledge extraction and canon processing
- **RDA Compatibility**: HKT-lite v1.0+

"@
    
    # Save the main file
    $ailHeader | Out-File -FilePath $outputFile -Encoding UTF8
    Write-Success "Conversation extracted to: $outputFile"
    
    # Generate additional processing files
    Generate-ProcessingFiles -MainFile $outputFile -OutputDir $OutputDir
    
    return $outputFile
}

function Generate-ProcessingFiles {
    param(
        [string]$MainFile,
        [string]$OutputDir
    )
    
    Write-Log "Generating processing files for HKT-lite workflow"
    
    $baseName = [System.IO.Path]::GetFileNameWithoutExtension($MainFile)
    
    # Create draft version for editing
    Copy-Item $MainFile (Join-Path $OutputDir "$baseName-draft.ail")
    
    # Create protocol file for processing steps
    $protocolContent = @"
---
header:
  id: SMF://hkt-lite.conversation.protocol.v1
  intent: PROCESSING_PROTOCOL
  status: DRAFT
  locale: vi-85
  version: "1.0.0"
  authority: HKT_LITE_PROCESSOR
  source_ref: "$(Split-Path $MainFile -Leaf)"
  tags: [protocol, processing, hkt-lite, conversation]
---

# Processing Protocol for Conversation: $baseName

## Phase 1: Initial Extraction
- [ ] Extract conversation content from HTML
- [ ] Generate AIL format with metadata
- [ ] Validate content structure

## Phase 2: Content Refinement
- [ ] Review extracted messages for accuracy
- [ ] Clean formatting and structure
- [ ] Identify key topics and entities

## Phase 3: Canon Integration
- [ ] Convert to HKT-lite storage format
- [ ] Generate AFC (Artifact Content) references
- [ ] Index for search and retrieval

## Phase 4: Knowledge Processing
- [ ] Extract actionable insights
- [ ] Tag with relevant domains
- [ ] Link to existing knowledge base

## Phase 5: Final Validation
- [ ] Verify AIL compliance
- [ ] Test integration with HKT-lite
- [ ] Archive source and processed files

"@
    
    $protocolContent | Out-File -FilePath (Join-Path $OutputDir "$baseName-protocol.ail") -Encoding UTF8
    
    # Create insight template
    $insightContent = @"
---
header:
  id: SMF://hkt-lite.conversation.insight.v1
  intent: KNOWLEDGE_INSIGHT
  status: PENDING
  locale: vi-85
  version: "1.0.0"
  authority: HKT_LITE_ANALYZER
  source_ref: "$(Split-Path $MainFile -Leaf)"
  tags: [insight, analysis, knowledge, hkt-lite]
---

# Knowledge Insights for Conversation: $baseName

## Key Topics Identified
- [Topic 1]: Brief description
- [Topic 2]: Brief description
- [Topic 3]: Brief description

## Technical Insights
- **Architecture**: Key architectural decisions or patterns
- **Implementation**: Technical implementation details
- **Integration**: Integration points and considerations

## Actionable Items
1. [Action 1]: Description and priority
2. [Action 2]: Description and priority
3. [Action 3]: Description and priority

## Related Resources
- Resource 1: Description and link
- Resource 2: Description and link
- Resource 3: Description and link

## Recommendations
- Recommendation 1: Detailed recommendation
- Recommendation 2: Detailed recommendation

"@
    
    $insightContent | Out-File -FilePath (Join-Path $OutputDir "$baseName-insight.ail") -Encoding UTF8
    
    Write-Success "Processing files generated in: $OutputDir"
}

# Main execution
Write-Log "Starting Vibe Conversation Extraction"
Write-Log "Input: $InputFile"
Write-Log "Output Directory: $OutputDir"

# Validate input file
if (!(Test-Path $InputFile)) {
    Write-Error "Input file not found: $InputFile"
    exit 1
}

# Create actor-specific output directory structure
$actorOutput = Join-Path $OutputDir "x/vibe-extractor/$(Get-Date -Format 'yyyyMMdd')"
if (!(Test-Path $actorOutput)) {
    New-Item -ItemType Directory -Path $actorOutput -Force | Out-Null
}

# Extract conversation
$resultFile = Extract-Conversation -InputFile $InputFile -OutputDir $actorOutput

Write-Success "Extraction completed successfully!"
Write-Log "Results saved to: $actorOutput"
Write-Log "Main file: $(Split-Path $resultFile -Leaf)"

# Show summary
Write-Host "`n=== Extraction Summary ===" -ForegroundColor $Colors.Blue
Write-Log "Source: $InputFile"
Write-Log "Output: $actorOutput"
Write-Log "Files created:"

Get-ChildItem $actorOutput -Filter "*.ail" | ForEach-Object {
    Write-Host "  - $($_.Name)" -ForegroundColor $Colors.Green
}