#!/bin/bash
#
# Eidetic Repository Cleanup Script
#
# Removes build artifacts, temporary files, and development cruft
# before committing to GitHub.
#
# Usage:
#   ./scripts/cleanup.sh --dry-run  # Preview what will be deleted
#   ./scripts/cleanup.sh            # Delete with confirmations
#   ./scripts/cleanup.sh --yes      # Delete without prompts (use carefully!)
#

set -e

# Colors for output
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Flags
DRY_RUN=false
SKIP_CONFIRM=false

# Parse arguments
for arg in "$@"; do
    case $arg in
        --dry-run)
            DRY_RUN=true
            shift
            ;;
        --yes)
            SKIP_CONFIRM=true
            shift
            ;;
        --help)
            echo "Usage: $0 [OPTIONS]"
            echo ""
            echo "Options:"
            echo "  --dry-run    Preview what will be deleted without actually deleting"
            echo "  --yes        Skip all confirmation prompts (use with caution!)"
            echo "  --help       Show this help message"
            exit 0
            ;;
    esac
done

# Change to project root
cd "$(dirname "$0")/.."

echo -e "${BLUE}======================================${NC}"
echo -e "${BLUE}  Eidetic Repository Cleanup${NC}"
echo -e "${BLUE}======================================${NC}"
echo ""

if [ "$DRY_RUN" = true ]; then
    echo -e "${YELLOW}🔍 DRY RUN MODE - Nothing will be deleted${NC}"
    echo ""
fi

# Track statistics
total_size=0
items_deleted=0
items_kept=0

# Function to get size of path
get_size() {
    if [ -e "$1" ]; then
        du -sh "$1" 2>/dev/null | cut -f1
    else
        echo "0K"
    fi
}

# Function to get size in KB
get_size_kb() {
    if [ -e "$1" ]; then
        du -sk "$1" 2>/dev/null | cut -f1
    else
        echo "0"
    fi
}

# Function to delete item
delete_item() {
    local path="$1"
    local description="$2"

    if [ ! -e "$path" ]; then
        echo -e "${GREEN}✓ $description - not found (already clean)${NC}"
        items_kept=$((items_kept + 1))
        return
    fi

    local size=$(get_size "$path")
    local size_kb=$(get_size_kb "$path")

    if [ "$DRY_RUN" = true ]; then
        echo -e "${YELLOW}📦 Would delete: $description ($size)${NC}"
        echo -e "   Path: $path"
        total_size=$((total_size + size_kb))
        items_deleted=$((items_deleted + 1))
    else
        echo -e "${RED}🗑️  Deleting: $description ($size)${NC}"
        echo -e "   Path: $path"
        rm -rf "$path"
        total_size=$((total_size + size_kb))
        items_deleted=$((items_deleted + 1))
    fi
}

# Function to ask for confirmation
ask_confirmation() {
    local category="$1"

    if [ "$SKIP_CONFIRM" = true ]; then
        return 0
    fi

    if [ "$DRY_RUN" = true ]; then
        return 0
    fi

    echo ""
    read -p "Delete $category? [y/N] " -n 1 -r
    echo ""
    if [[ ! $REPLY =~ ^[Yy]$ ]]; then
        echo -e "${YELLOW}⏭️  Skipping $category${NC}"
        return 1
    fi
    return 0
}

echo -e "${BLUE}1. Checking build artifacts...${NC}"
echo ""

if ask_confirmation "build artifacts"; then
    delete_item "target" "Rust build artifacts (target/)"
    delete_item "src-tauri/target" "Tauri build artifacts (src-tauri/target/)"
    delete_item "node_modules" "Node.js dependencies (node_modules/)"
    delete_item "dist" "Frontend build output (dist/)"
    delete_item "dist-ssr" "SSR build output (dist-ssr/)"
fi

echo ""
echo -e "${BLUE}2. Checking database files...${NC}"
echo ""

if ask_confirmation "database files"; then
    # Find and delete all .db files
    while IFS= read -r -d '' db_file; do
        delete_item "$db_file" "Database file"
    done < <(find . -name "*.db" -o -name "*.db-shm" -o -name "*.db-wal" 2>/dev/null | grep -v node_modules | tr '\n' '\0')
fi

echo ""
echo -e "${BLUE}3. Checking lock files...${NC}"
echo ""

if ask_confirmation "lock files (they will regenerate)"; then
    delete_item "package-lock.json" "NPM lock file"
    delete_item "src-tauri/Cargo.lock" "Cargo lock file"
fi

echo ""
echo -e "${BLUE}4. Checking IDE files...${NC}"
echo ""

# Ask about .vscode separately (user might want to keep settings)
if [ -d ".vscode" ]; then
    echo -e "${YELLOW}⚠️  Found .vscode/ directory${NC}"
    echo "   This contains your VS Code settings and might be useful to commit."
    if [ "$DRY_RUN" = false ] && [ "$SKIP_CONFIRM" = false ]; then
        read -p "Delete .vscode/? [y/N] " -n 1 -r
        echo ""
        if [[ $REPLY =~ ^[Yy]$ ]]; then
            delete_item ".vscode" "VS Code settings"
        else
            echo -e "${GREEN}✓ Keeping .vscode/${NC}"
            items_kept=$((items_kept + 1))
        fi
    elif [ "$DRY_RUN" = true ]; then
        echo -e "${YELLOW}📦 Would ask about: .vscode/${NC}"
    fi
fi

delete_item ".idea" "IntelliJ IDEA files"
delete_item ".helix" "Helix editor files"

# Find and delete swap files
while IFS= read -r -d '' swap_file; do
    delete_item "$swap_file" "Editor swap file"
done < <(find . \( -name "*.swp" -o -name "*.swo" -o -name "*~" \) 2>/dev/null | tr '\n' '\0')

echo ""
echo -e "${BLUE}5. Checking OS files...${NC}"
echo ""

if ask_confirmation "OS-specific files"; then
    # Find and delete OS files
    while IFS= read -r -d '' os_file; do
        delete_item "$os_file" "OS-specific file"
    done < <(find . \( -name ".DS_Store" -o -name "Thumbs.db" -o -name "desktop.ini" \) 2>/dev/null | tr '\n' '\0')
fi

echo ""
echo -e "${BLUE}6. Checking log files...${NC}"
echo ""

if ask_confirmation "log files"; then
    while IFS= read -r -d '' log_file; do
        delete_item "$log_file" "Log file"
    done < <(find . -name "*.log" 2>/dev/null | grep -v node_modules | tr '\n' '\0')

    delete_item "npm-debug.log" "NPM debug log"
fi

echo ""
echo -e "${BLUE}7. Checking temporary files...${NC}"
echo ""

if ask_confirmation "temporary files"; then
    while IFS= read -r -d '' temp_file; do
        delete_item "$temp_file" "Temporary file"
    done < <(find . \( -name "*.tmp" -o -name "*.temp" \) 2>/dev/null | grep -v node_modules | tr '\n' '\0')

    delete_item ".cache" "Cache directory"
fi

# Summary
echo ""
echo -e "${BLUE}======================================${NC}"
echo -e "${BLUE}  Cleanup Summary${NC}"
echo -e "${BLUE}======================================${NC}"
echo ""

# Convert KB to human-readable
if [ $total_size -lt 1024 ]; then
    size_human="${total_size}K"
elif [ $total_size -lt 1048576 ]; then
    size_human="$(echo "scale=1; $total_size/1024" | bc)M"
else
    size_human="$(echo "scale=2; $total_size/1048576" | bc)G"
fi

if [ "$DRY_RUN" = true ]; then
    echo -e "${YELLOW}Would delete: $items_deleted items${NC}"
    echo -e "${YELLOW}Would free: ~$size_human${NC}"
else
    echo -e "${RED}Deleted: $items_deleted items${NC}"
    echo -e "${RED}Freed: ~$size_human${NC}"
fi

echo -e "${GREEN}Kept: $items_kept items${NC}"
echo ""

# Git status
echo -e "${BLUE}======================================${NC}"
echo -e "${BLUE}  Git Status${NC}"
echo -e "${BLUE}======================================${NC}"
echo ""

if command -v git &> /dev/null; then
    git status --short | head -20

    echo ""
    echo -e "${YELLOW}Untracked files:${NC}"
    git ls-files --others --exclude-standard | wc -l | xargs echo "  Count:"

    # Check for large files
    echo ""
    echo -e "${BLUE}Checking for large files (>10MB)...${NC}"
    large_files=$(find . -type f -size +10M 2>/dev/null | grep -v ".git" | grep -v "node_modules" | grep -v "target" || true)

    if [ -n "$large_files" ]; then
        echo -e "${RED}⚠️  WARNING: Large files detected!${NC}"
        echo "$large_files" | while read -r file; do
            size=$(du -h "$file" | cut -f1)
            echo -e "   ${RED}$size${NC} - $file"
        done
        echo ""
        echo -e "${YELLOW}Consider using Git LFS for large files or adding them to .gitignore${NC}"
    else
        echo -e "${GREEN}✓ No large files detected${NC}"
    fi

    # Repository size
    echo ""
    repo_size=$(du -sh .git 2>/dev/null | cut -f1)
    echo -e "Repository size: ${BLUE}$repo_size${NC}"

else
    echo -e "${YELLOW}Git not found, skipping git status${NC}"
fi

echo ""

if [ "$DRY_RUN" = true ]; then
    echo -e "${YELLOW}To actually delete files, run:${NC}"
    echo -e "  ${BLUE}./scripts/cleanup.sh${NC}"
    echo ""
    echo -e "${YELLOW}Or to skip confirmations:${NC}"
    echo -e "  ${BLUE}./scripts/cleanup.sh --yes${NC}"
else
    echo -e "${GREEN}✅ Cleanup complete!${NC}"
    echo ""
    echo -e "${BLUE}Next steps:${NC}"
    echo -e "  1. Review changes: ${YELLOW}git status${NC}"
    echo -e "  2. Reinstall dependencies: ${YELLOW}npm install${NC}"
    echo -e "  3. Test the build: ${YELLOW}npm run tauri build${NC}"
    echo -e "  4. Commit and push: ${YELLOW}git add . && git commit && git push${NC}"
fi

echo ""
