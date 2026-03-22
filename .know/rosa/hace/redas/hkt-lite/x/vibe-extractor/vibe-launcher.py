#!/usr/bin/env python3
"""
Vibe Extractor Launcher - Cross-platform launcher
Automatically detects and uses the best available Python/pip
"""

import os
import sys
import subprocess
import platform
from pathlib import Path

def check_python():
    """Check if Python is available and get version info."""
    try:
        result = subprocess.run([sys.executable, "--version"], 
                                capture_output=True, text=True)
        if result.returncode == 0:
            version_line = result.stdout.strip() or result.stderr.strip()
            print(f"✓ Python found: {version_line}")
            return True, sys.executable
    except Exception as e:
        print(f"✗ Python check failed: {e}")
        return False, None

def check_pip():
    """Check if pip is available."""
    try:
        result = subprocess.run([sys.executable, "-m", "pip", "--version"], 
                                capture_output=True, text=True)
        if result.returncode == 0:
            print(f"✓ pip found: {result.stdout.strip()}")
            return True
    except Exception as e:
        print(f"✗ pip check failed: {e}")
        return False

def install_dependencies():
    """Install optional dependencies."""
    print("Installing optional dependencies...")
    try:
        subprocess.run([
            sys.executable, "-m", "pip", "install", 
            "beautifulsoup4", "lxml", "--user"
        ], check=True)
        print("✓ Dependencies installed successfully")
        return True
    except subprocess.CalledProcessError as e:
        print(f"✗ Failed to install dependencies: {e}")
        print("Tool will work with built-in modules only")
        return False

def get_extractor_script():
    """Get the path to the extractor script."""
    current_dir = Path(__file__).parent
    script_path = current_dir / "vibe-extract-conversation.py"
    
    if script_path.exists():
        return str(script_path)
    else:
        print("✗ vibe-extract-conversation.py not found in current directory")
        return None

def main():
    """Main launcher function."""
    print("🚀 Vibe Extractor Launcher")
    print("=" * 40)
    
    # Check Python
    python_ok, python_path = check_python()
    if not python_ok:
        print("❌ Python not available. Please install Python 3.7+")
        return 1
    
    # Check pip
    pip_ok = check_pip()
    
    # Platform info
    print(f"Platform: {platform.system()} {platform.release()}")
    print(f"Python executable: {python_path}")
    
    # Get extractor script
    extractor_script = get_extractor_script()
    if not extractor_script:
        return 1
    
    print(f"Extractor script: {extractor_script}")
    
    # Optional: Install dependencies
    if pip_ok and len(sys.argv) > 1 and sys.argv[1] == "--install-deps":
        install_dependencies()
        sys.argv.remove("--install-deps")
    
    # Pass through to main extractor
    if len(sys.argv) > 1:
        # User provided arguments, run extractor
        print("\n🎯 Running Vibe Extractor...")
        try:
            result = subprocess.run([python_path, extractor_script] + sys.argv[1:])
            return result.returncode
        except KeyboardInterrupt:
            print("\n⚠️  Extraction interrupted by user")
            return 1
        except Exception as e:
            print(f"❌ Error running extractor: {e}")
            return 1
    else:
        # Show usage
        print("\n📖 Usage:")
        print(f"  {sys.argv[0]} <input_file> [output_dir] [options]")
        print(f"  {sys.argv[0]} --install-deps  # Install optional dependencies")
        print("\n📋 Examples:")
        print(f"  {sys.argv[0]} conversation.html")
        print(f"  {sys.argv[0]} conversation.html ./output")
        print(f"  {sys.argv[0]} --install-deps")
        print("\n🔧 Options:")
        print("  --no-color        Disable colored output")
        print("  --actor-path PATH Custom actor output path")
        return 0

if __name__ == "__main__":
    sys.exit(main())