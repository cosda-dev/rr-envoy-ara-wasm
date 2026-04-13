#!/usr/bin/env python3
"""
Test runner for vibe extractor Python version
Simple test to verify the extraction works
"""

import os
import sys
from pathlib import Path

# Add current directory to path for imports
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

def create_test_html():
    """Create a test HTML file."""
    test_html = """<!DOCTYPE html>
<html>
<head>
    <title>Python Vibe Extractor Test</title>
</head>
<body>
    <div class="conversation">
        <div class="message user">
            <p>How do I integrate HKT-lite with ROS using Python?</p>
        </div>
        <div class="message assistant">
            <p>To integrate HKT-lite with ROS architecture using Python:</p>
            <p>1. Set up RDA on Hace device</p>
            <p>2. Configure A3 actor topology</p>
            <p>3. Use Python for data processing</p>
        </div>
        <div class="message user">
            <p>What about the storage format in Python?</p>
        </div>
        <div class="message assistant">
            <p>HKT-lite uses AIL format for storage, which can be processed with Python:</p>
            <pre>
---
header:
  id: SMF://hkt-lite.python.v1
  intent: PROCESS_PYTHON
  status: ACTIVE
---
            </pre>
        </div>
    </div>
</body>
</html>"""
    
    with open("test-python.html", "w", encoding="utf-8") as f:
        f.write(test_html)
    
    print("Created test-python.html")
    return "test-python.html"

def main():
    """Main test function."""
    print("Testing Vibe Conversation Extractor (Python Version)...")
    print("=" * 50)
    
    # Create test HTML
    test_file = create_test_html()
    
    # Run the extraction
    print("Running extraction...")
    
    # Import and run the extractor
    try:
        from vibe_extract_conversation import main as extractor_main
        
        # Simulate command line arguments
        sys.argv = [sys.argv[0], test_file, "./python-test-results"]
        extractor_main()
        
        print("\nTest completed!")
        print("Check ./python-test-results directory for output files")
        
    except ImportError as e:
        print(f"Error importing extractor: {e}")
        print("Make sure vibe-extract-conversation.py is in the same directory")
        sys.exit(1)
    except Exception as e:
        print(f"Error during extraction: {e}")
        sys.exit(1)

if __name__ == "__main__":
    main()