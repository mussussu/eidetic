# Testing Search with Similarity Threshold

## Changes Made

1. **Added similarity threshold of 0.25** in [db.rs:189-190](src-tauri/src/db.rs#L189-L190)
   - Only results with >25% similarity are returned
   - Filters out irrelevant screenshots

2. **Added detailed logging** in [db.rs:192-201](src-tauri/src/db.rs#L192-L201)
   - Shows total results above threshold
   - Displays top 10 results with similarity scores
   - Format: `1. filename.png (similarity: 0.854)`

## How to Test

1. **Run the app:**
   ```bash
   ./run-dev.sh
   ```

2. **Open the app in browser** (it should auto-open or go to the URL shown)

3. **Try searches and watch the terminal:**
   - Search: "terminal" - should show screenshots with terminals
   - Search: "code" - should show code/editor screenshots
   - Search: "browser" - should show browser screenshots

4. **Check the logs** - you'll see:
   ```
   [DB] Found 12 results above similarity threshold 0.25
   [DB]   1. Screenshot from 2025-12-11 13-31-43.png (similarity: 0.854)
   [DB]   2. Screenshot from 2025-12-11 13-19-43.png (similarity: 0.723)
   [DB]   3. Screenshot from 2025-09-07 17-49-27.png (similarity: 0.612)
   ...
   ```

## Expected Behavior

**Before (without threshold):**
- Returns top 50 results regardless of relevance
- Many irrelevant screenshots in results
- Can't tell which results are good

**After (with 0.25 threshold):**
- Only returns truly relevant screenshots
- Fewer but better results
- Clear similarity scores in logs
- Easy to tune threshold if needed

## Tuning the Threshold

If you want to adjust the threshold, edit [db.rs:189](src-tauri/src/db.rs#L189):

```rust
const MIN_SIMILARITY: f64 = 0.25;  // Change this value
```

**Recommended ranges:**
- `0.20` - More results, some less relevant
- `0.25` - **Balanced (current)** ✅
- `0.30` - Stricter, only very relevant
- `0.35` - Very strict, might miss some results

## Next Steps

If the threshold works well, we can:
1. Make it configurable in the UI (slider)
2. Add it as a URL parameter
3. Show similarity scores in the UI (badges on screenshots)
