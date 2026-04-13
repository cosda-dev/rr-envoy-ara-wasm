#!/bin/bash
# Test runner for vibe extractor
# Simple test to verify the extraction works

echo "Testing Vibe Conversation Extractor..."
echo "====================================="

# Create test HTML content
cat > test.html << 'EOF'
<!DOCTYPE html>
<html>
<head>
    <title>HKT-lite Integration Test</title>
</head>
<body>
    <div class="conversation">
        <div class="message user">
            <p>How do I integrate HKT-lite with ROS?</p>
        </div>
        <div class="message assistant">
            <p>To integrate HKT-lite with ROS architecture:</p>
            <p>1. Set up RDA on Hace device</p>
            <p>2. Configure A3 actor topology</p>
        </div>
    </div>
</body>
</html>
EOF

echo "Created test.html"
echo "Running extraction..."

# Run the extraction
bash vibe-extract-conversation.sh test.html ./test-results

echo ""
echo "Test completed!"
echo "Check ./test-results directory for output files"