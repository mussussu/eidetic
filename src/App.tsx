import { useState, useEffect, useCallback } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { SearchBar } from './components/SearchBar';
import { MasonryGrid } from './components/MasonryGrid';
import { Stats } from './components/Stats';
import { FolderSettings } from './components/FolderSettings';
import type { Screenshot, SearchResult } from './types';
import { sortBySimilarity } from './types';

function App() {
  const [screenshots, setScreenshots] = useState<Screenshot[]>([]);
  const [searchResults, setSearchResults] = useState<SearchResult[]>([]);
  const [isSearching, setIsSearching] = useState(false);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [searchQuery, setSearchQuery] = useState('');
  const [showFolderSettings, setShowFolderSettings] = useState(false);

  // Fetch recent screenshots
  const fetchRecentScreenshots = useCallback(async () => {
    try {
      setLoading(true);
      setError(null);
      const recent = await invoke<Screenshot[]>('get_recent_screenshots', {
        limit: 50, // Show 50 most recent
      });
      console.log('[App] Fetched recent screenshots:', recent.length);
      setScreenshots(recent);
    } catch (err) {
      console.error('[App] Error fetching screenshots:', err);
      setError(err instanceof Error ? err.message : 'Failed to load screenshots');
    } finally {
      setLoading(false);
    }
  }, []);

  // Initial load
  useEffect(() => {
    fetchRecentScreenshots();
  }, [fetchRecentScreenshots]);

  // Listen for new screenshots being indexed
  useEffect(() => {
    const unlisten = listen('screenshot-indexed', (event) => {
      console.log('[App] Screenshot indexed:', event.payload);
      // Refresh the grid to show the new screenshot
      fetchRecentScreenshots();
    });

    return () => {
      unlisten.then((fn) => fn());
    };
  }, [fetchRecentScreenshots]);

  // Handle search results
  const handleSearch = useCallback((results: SearchResult[]) => {
    console.log('[App] Search results:', results.length);
    setSearchResults(results);
    setIsSearching(results.length > 0);
  }, []);

  // Handle search close
  const handleSearchClose = useCallback(() => {
    console.log('[App] Search closed');
    setSearchResults([]);
    setIsSearching(false);
    setSearchQuery('');
  }, []);

  // Debounced search effect
  useEffect(() => {
    const timer = setTimeout(() => {
      if (searchQuery.trim()) {
        console.log('[App] Searching for:', searchQuery);
        invoke<SearchResult[]>('search_screenshots', { query: searchQuery })
          .then((results) => {
            console.log('[App] Search results:', results);
            handleSearch(results);
          })
          .catch((err) => {
            console.error('[App] Search error:', err);
          });
      } else if (searchQuery === '') {
        // Empty query - show all
        handleSearchClose();
      }
    }, 500);

    return () => clearTimeout(timer);
  }, [searchQuery, handleSearch, handleSearchClose]);

  // Handle screenshot deletion
  const handleDelete = useCallback(
    async (id: number) => {
      try {
        await invoke('delete_screenshot', { id });
        console.log('[App] Screenshot deleted:', id);
        // Refresh the grid
        fetchRecentScreenshots();
        // Clear from search results if present
        setSearchResults((prev) => prev.filter((r) => r.screenshot.id !== id));
      } catch (err) {
        console.error('[App] Error deleting screenshot:', err);
        alert('Failed to delete screenshot: ' + (err instanceof Error ? err.message : 'Unknown error'));
      }
    },
    [fetchRecentScreenshots]
  );

  // Determine which screenshots to display
  const displayedScreenshots = isSearching
    ? sortBySimilarity(searchResults).map((r) => r.screenshot)
    : screenshots;

  return (
    <div className="min-h-screen bg-gradient-to-br from-gray-50 to-gray-100">
      {/* Header */}
      <header className="sticky top-0 z-40 bg-white/80 backdrop-blur-lg border-b border-gray-200/50 shadow-sm">
        <div className="max-w-7xl mx-auto px-6 py-4">
          <div className="flex items-center justify-between">
            {/* Logo and Title */}
            <div className="flex items-center gap-3">
              <div className="w-10 h-10 rounded-xl bg-gradient-to-br from-blue-500 to-purple-600 flex items-center justify-center shadow-lg">
                <svg
                  className="w-6 h-6 text-white"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth={2}
                    d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
                  />
                </svg>
              </div>
              <div>
                <h1 className="text-xl font-bold text-gray-900">Eidetic</h1>
                <p className="text-xs text-gray-500">
                  Photographic memory for your screenshots
                </p>
              </div>
            </div>

            {/* Simple Search Bar */}
            <div className="flex items-center gap-2 flex-1 max-w-md">
              <div className="relative flex-1">
                <input
                  type="text"
                  value={searchQuery}
                  placeholder="Search screenshots by vibe..."
                  className="w-full px-4 py-2 pl-10 pr-10 rounded-lg border border-gray-300 focus:border-blue-500 focus:ring-2 focus:ring-blue-200 outline-none transition-all text-gray-900 bg-white"
                  onChange={(e) => setSearchQuery(e.target.value)}
                />
                <svg
                  className="absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-400"
                  fill="none"
                  stroke="currentColor"
                  viewBox="0 0 24 24"
                >
                  <path
                    strokeLinecap="round"
                    strokeLinejoin="round"
                    strokeWidth={2}
                    d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
                  />
                </svg>
                {searchQuery && (
                  <button
                    onClick={() => setSearchQuery('')}
                    className="absolute right-3 top-1/2 -translate-y-1/2 text-gray-400 hover:text-gray-600"
                  >
                    <svg className="w-4 h-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                      <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M6 18L18 6M6 6l12 12" />
                    </svg>
                  </button>
                )}
              </div>
            </div>

            {/* Settings Button */}
            <button
              onClick={() => setShowFolderSettings(true)}
              className="flex items-center gap-2 px-4 py-2 rounded-lg border border-gray-300 bg-white hover:bg-gray-50 text-gray-700 transition-colors"
              title="Manage watched folders"
            >
              <svg className="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z" />
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
              </svg>
              <span className="font-medium">Settings</span>
            </button>
          </div>
        </div>
      </header>

      {/* Main Content */}
      <main className="max-w-7xl mx-auto px-6 py-8">
        {/* Stats Section */}
        <div className="mb-8 animate-fade-in">
          <Stats />
        </div>

        {/* Search Results Badge */}
        {isSearching && (
          <div className="mb-6 flex items-center justify-between animate-fade-in">
            <div className="flex items-center gap-3">
              <div className="px-4 py-2 rounded-full bg-gradient-to-r from-blue-500 to-purple-600 text-white text-sm font-medium shadow-lg">
                {searchResults.length} search result
                {searchResults.length !== 1 ? 's' : ''}
              </div>
              <button
                onClick={handleSearchClose}
                className="text-sm text-gray-600 hover:text-gray-900 underline"
              >
                Clear search
              </button>
            </div>
          </div>
        )}

        {/* Loading State */}
        {loading && (
          <div className="flex items-center justify-center py-20">
            <div className="text-center">
              <div className="inline-flex items-center justify-center w-16 h-16 rounded-full bg-gradient-to-br from-blue-500 to-purple-600 mb-4 animate-pulse">
                <svg
                  className="w-8 h-8 text-white animate-spin"
                  fill="none"
                  viewBox="0 0 24 24"
                >
                  <circle
                    className="opacity-25"
                    cx="12"
                    cy="12"
                    r="10"
                    stroke="currentColor"
                    strokeWidth="4"
                  />
                  <path
                    className="opacity-75"
                    fill="currentColor"
                    d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                  />
                </svg>
              </div>
              <p className="text-gray-600 font-medium">Loading screenshots...</p>
            </div>
          </div>
        )}

        {/* Error State */}
        {error && (
          <div className="mb-6 p-4 rounded-xl bg-red-50 border border-red-200 text-red-700 animate-fade-in">
            <strong>Error:</strong> {error}
          </div>
        )}

        {/* Screenshots Grid */}
        {!loading && !error && (
          <div className="animate-fade-in">
            <MasonryGrid screenshots={displayedScreenshots} onDelete={handleDelete} />
          </div>
        )}
      </main>

      {/* Search Bar Overlay */}
      <SearchBar onSearch={handleSearch} onClose={handleSearchClose} />

      {/* Folder Settings Modal */}
      <FolderSettings
        isOpen={showFolderSettings}
        onClose={() => setShowFolderSettings(false)}
      />

      {/* Footer */}
      <footer className="mt-16 pb-8 text-center text-sm text-gray-500">
        <p>
          Eidetic - Local-first screenshot search powered by AI
        </p>
        <p className="mt-1">
          All processing happens on your device. Your data never leaves your computer.
        </p>
      </footer>
    </div>
  );
}

export default App;
