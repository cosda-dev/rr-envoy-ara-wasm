#!/bin/bash

# Vibe Extractor Configuration for HKT-lite RDA
# Configuration file for the vibe conversation extraction tool

# Default settings
DEFAULT_OUTPUT_DIR="./extracted"
MAX_CONTENT_LINES=1000
EXTRACT_METHODS=("chatgpt" "html" "text")
VALID_FILE_EXTENSIONS=(".html" ".htm" ".md" ".txt")

# HKT-lite specific settings
HKT_LITE_SPACE="HA"
HKT_LITE_ACTOR="vibe-extractor"
HKT_LITE_VERSION="1.0.0"

# Processing phases
PHASES=("extraction" "refinement" "integration" "validation")

# Output formats
OUTPUT_FORMATS=("ail" "draft" "protocol" "insight")

# Validation rules
MIN_CONTENT_LENGTH=50
MAX_TITLE_LENGTH=200
REQUIRED_FIELDS=("header" "content" "metadata")

# Logging configuration
LOG_LEVEL="INFO"  # DEBUG, INFO, WARNING, ERROR
LOG_FILE=""

# Actor-specific paths
ACTOR_BASE_PATH="t:/hace/.know/rda/hkt-lite/x"
ACTOR_OUTPUT_SUBDIR="vibe-extractor"

# AIL compliance settings
AIL_VERSION="v1.0"
AIL_SCHEMA_VALIDATION=true
AIL_REQUIRED_HEADERS=("id" "intent" "status" "version" "authority")

# Content filtering
FILTER_EMPTY_LINES=true
FILTER_HTML_TAGS=true
NORMALIZE_WHITESPACE=true

# Knowledge extraction patterns
TOPIC_PATTERNS=(
    "architecture|design|pattern"
    "implementation|code|function"
    "integration|api|interface"
    "requirement|specification|feature"
)

# Entity extraction patterns
ENTITY_PATTERNS=(
    "[A-Z][a-z]+[A-Z][a-z]*"  # CamelCase
    "[A-Z]{2,}"               # Acronyms
    "\\b[A-Z][a-z]+\\b"       # Capitalized words
)

# Export settings
EXPORT_TIMESTAMP_FORMAT="%Y%m%d_%H%M%S"
EXPORT_FILE_PREFIX="conversation"
EXPORT_METADATA_INCLUDE=true

# Validation thresholds
MIN_EXTRACTED_MESSAGES=3
MAX_EXTRACTED_MESSAGES=500
MIN_MESSAGE_LENGTH=10
MAX_MESSAGE_LENGTH=2000