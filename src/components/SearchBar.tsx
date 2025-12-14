import { Command } from 'cmdk';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { Search, Loader2, Sparkles } from 'lucide-react';
import { useEffect, useState, useCallback, useRef } from 'react';
import type { SearchResult } from '../types';

interface SearchBarProps {
  onSearch: (results: SearchResult[]) => void;
  onClose?: () => void;
}

export function SearchBar({ onSearch, onClose }: SearchBarProps) {
  const [open, setOpen] = useState(false);
  const [query, setQuery] = useState('');
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const debounceTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

  // Listen for global shortcut trigger (Cmd+Shift+E)
  useEffect(() => {
    const unlisten = listen('focus-search', () => {
      setOpen(true);
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, []);

  // Handle keyboard shortcuts
  useEffect(() => {
    const handleKeyDown = (e: KeyboardEvent) => {
      // Cmd+Shift+E or Cmd+K to open
      if ((e.metaKey && e.shiftKey && e.key === 'e') || (e.metaKey && e.key === 'k')) {
        e.preventDefault();
        setOpen(true);
      }

      // Escape to close
      if (e.key === 'Escape') {
        setOpen(false);
        setQuery('');
        setError(null);
        onClose?.();
      }
    };

    document.addEventListener('keydown', handleKeyDown);
    return () => document.removeEventListener('keydown', handleKeyDown);
  }, [onClose]);

  // Debounced search function
  const performSearch = useCallback(
    async (searchQuery: string) => {
      if (!searchQuery.trim()) {
        onSearch([]);
        return;
      }

      setLoading(true);
      setError(null);

      try {
        const results = await invoke<SearchResult[]>('search_screenshots', {
          query: searchQuery,
        });

        console.log(`[SearchBar] Found ${results.length} results for "${searchQuery}"`);
        onSearch(results);
      } catch (err) {
        console.error('[SearchBar] Search error:', err);
        setError(err instanceof Error ? err.message : 'Search failed');
        onSearch([]);
      } finally {
        setLoading(false);
      }
    },
    [onSearch]
  );

  // Handle input change with debouncing
  const handleInputChange = useCallback(
    (value: string) => {
      setQuery(value);

      // Clear existing timer
      if (debounceTimer.current) {
        clearTimeout(debounceTimer.current);
      }

      // Set new timer for debounced search
      debounceTimer.current = setTimeout(() => {
        performSearch(value);
      }, 300);
    },
    [performSearch]
  );

  // Cleanup debounce timer on unmount
  useEffect(() => {
    return () => {
      if (debounceTimer.current) {
        clearTimeout(debounceTimer.current);
      }
    };
  }, []);

  // Handle dialog open/close
  const handleOpenChange = (isOpen: boolean) => {
    setOpen(isOpen);
    if (!isOpen) {
      setQuery('');
      setError(null);
      onClose?.();
    }
  };

  if (!open) return null;

  return (
    <div
      className="fixed inset-0 z-50 flex items-start justify-center pt-[20vh] px-4"
      onClick={() => handleOpenChange(false)}
    >
      {/* Backdrop with blur */}
      <div className="absolute inset-0 bg-black/20 backdrop-blur-sm" />

      {/* Command Palette */}
      <Command
        className="relative w-full max-w-2xl bg-white/95 backdrop-blur-xl rounded-2xl shadow-2xl border border-gray-200/50 overflow-hidden"
        onClick={(e) => e.stopPropagation()}
        shouldFilter={false} // We handle filtering via backend search
      >
        {/* Search Input */}
        <div className="flex items-center gap-3 px-4 py-4 border-b border-gray-200/50">
          {loading ? (
            <Loader2 className="w-5 h-5 text-gray-400 animate-spin" />
          ) : (
            <Search className="w-5 h-5 text-gray-400" />
          )}

          <Command.Input
            value={query}
            onValueChange={handleInputChange}
            placeholder="Search by vibe: 'minimalist login page'..."
            className="flex-1 text-base bg-transparent border-none outline-none placeholder:text-gray-400 text-gray-900"
            autoFocus
          />

          {query && (
            <button
              onClick={() => {
                setQuery('');
                onSearch([]);
              }}
              className="text-sm text-gray-500 hover:text-gray-700 px-2 py-1 rounded-md hover:bg-gray-100 transition-colors"
            >
              Clear
            </button>
          )}
        </div>

        {/* Results hint or error */}
        {error ? (
          <div className="px-4 py-3 text-sm text-red-600 bg-red-50 border-b border-red-100">
            <span className="font-medium">Error:</span> {error}
          </div>
        ) : (
          query && (
            <div className="px-4 py-2 text-xs text-gray-500 bg-gray-50/50 border-b border-gray-200/50 flex items-center gap-2">
              <Sparkles className="w-3.5 h-3.5" />
              <span>
                {loading
                  ? 'Searching with AI...'
                  : 'Semantic search powered by CLIP'}
              </span>
            </div>
          )
        )}

        {/* Empty state */}
        {!query && (
          <Command.Empty>
            <div className="px-4 py-12 text-center">
              <div className="inline-flex items-center justify-center w-16 h-16 rounded-full bg-gradient-to-br from-blue-500 to-purple-600 mb-4">
                <Search className="w-8 h-8 text-white" />
              </div>
              <h3 className="text-lg font-semibold text-gray-900 mb-2">
                Search Your Screenshots
              </h3>
              <p className="text-sm text-gray-500 max-w-sm mx-auto mb-4">
                Describe what you're looking for naturally. Try "code with dark theme" or
                "meeting notes"
              </p>
              <div className="inline-flex items-center gap-2 px-3 py-1.5 rounded-full bg-gray-100 text-xs text-gray-600">
                <kbd className="px-2 py-0.5 rounded bg-white border border-gray-300 shadow-sm font-mono">
                  ⌘
                </kbd>
                <kbd className="px-2 py-0.5 rounded bg-white border border-gray-300 shadow-sm font-mono">
                  ⇧
                </kbd>
                <kbd className="px-2 py-0.5 rounded bg-white border border-gray-300 shadow-sm font-mono">
                  E
                </kbd>
                <span className="ml-1">to open anytime</span>
              </div>
            </div>
          </Command.Empty>
        )}

        {/* Keyboard hints */}
        <div className="px-4 py-2.5 bg-gray-50/80 border-t border-gray-200/50 flex items-center justify-between text-xs text-gray-500">
          <div className="flex items-center gap-3">
            <div className="flex items-center gap-1.5">
              <kbd className="px-1.5 py-0.5 rounded bg-white border border-gray-300 shadow-sm font-mono text-[10px]">
                ↵
              </kbd>
              <span>to select</span>
            </div>
            <div className="flex items-center gap-1.5">
              <kbd className="px-1.5 py-0.5 rounded bg-white border border-gray-300 shadow-sm font-mono text-[10px]">
                ↑↓
              </kbd>
              <span>to navigate</span>
            </div>
          </div>
          <div className="flex items-center gap-1.5">
            <kbd className="px-1.5 py-0.5 rounded bg-white border border-gray-300 shadow-sm font-mono text-[10px]">
              esc
            </kbd>
            <span>to close</span>
          </div>
        </div>
      </Command>
    </div>
  );
}
