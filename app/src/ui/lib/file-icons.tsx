import * as React from 'react'

export function renderTreeFolderIcon(): JSX.Element {
  return (
    <svg
      className="tree-folder-icon"
      viewBox="0 0 16 16"
      width="14"
      height="14"
      aria-hidden={true}
    >
      <path
        fill="currentColor"
        d="M1.75 2.5A1.75 1.75 0 0 0 0 4.25v7.5C0 12.716.784 13.5 1.75 13.5h12.5A1.75 1.75 0 0 0 16 11.75v-6A1.75 1.75 0 0 0 14.25 4H8.56l-1.22-1.22A.75.75 0 0 0 6.81 2.5H1.75ZM1.5 4.25a.25.25 0 0 1 .25-.25h4.75l1.28 1.28a.75.75 0 0 0 .53.22h5.94a.25.25 0 0 1 .25.25v6a.25.25 0 0 1-.25.25H1.75a.25.25 0 0 1-.25-.25v-7.5Z"
      />
    </svg>
  )
}

export function renderFileTypeIcon(filePath: string): JSX.Element {
  const lowerPath = filePath.toLowerCase()
  const baseName = lowerPath.split('/').pop() || lowerPath
  const dotIdx = baseName.lastIndexOf('.')
  const ext = dotIdx >= 0 ? baseName.slice(dotIdx + 1) : ''

  // Docker files
  if (
    baseName === 'dockerfile' ||
    baseName.startsWith('dockerfile.') ||
    baseName.startsWith('docker-compose.') ||
    baseName === '.dockerignore'
  ) {
    return (
      <svg
        className="tree-file-icon"
        style={{ color: '#2496ed' }}
        viewBox="0 0 16 16"
        width="14"
        height="14"
        aria-hidden={true}
      >
        <path
          fill="currentColor"
          d="M6.2 3.2h1.6v1.5H6.2V3.2Zm2 0h1.6v1.5H8.2V3.2Zm-4 1.9h1.6v1.5H4.2V5.1Zm2 0h1.6v1.5H6.2V5.1Zm2 0h1.6v1.5H8.2V5.1Zm-6 1.9h1.6v1.5H2.2V7Zm2 0h1.6v1.5H4.2V7Zm2 0h1.6v1.5H6.2V7Zm2 0h1.6v1.5H8.2V7Zm2 0h1.6v1.5h-1.6V7Zm3.55.55c-.55-.35-1.3-.38-1.85-.18-.12-.62-.55-1.12-1.08-1.42l-.28-.16-.18.27c-.28.43-.36 1.08-.15 1.56-.32.18-.85.23-1.26.23H1.05l-.07.38c-.14.88.06 1.76.56 2.48.62.9 1.65 1.38 2.98 1.38 2.75 0 4.94-1.22 6.08-3.44.48.03 1.24-.01 1.67-.78l.15-.27-.27-.05Z"
        />
      </svg>
    )
  }

  // Shell scripts (`>_` badge)
  if (ext === 'sh' || ext === 'bash' || ext === 'zsh' || ext === 'fish') {
    return (
      <svg
        className="tree-file-icon"
        style={{ color: '#d2689c' }}
        viewBox="0 0 16 16"
        width="14"
        height="14"
        aria-hidden={true}
      >
        <rect
          x="1.5"
          y="2.25"
          width="13"
          height="11.5"
          rx="2.2"
          fill="currentColor"
        />
        <path
          fill="#1e2228"
          d="M4.2 5.45 7.45 8 4.2 10.55l-.75-.95L5.85 8 3.45 6.4l.75-.95Zm3.8 4.1h3.8v1.2H8v-1.2Z"
        />
      </svg>
    )
  }

  // PHP / Code cube (`DriverAppSubComponent.php`)
  if (ext === 'php') {
    return (
      <svg
        className="tree-file-icon"
        style={{ color: '#42b4f5' }}
        viewBox="0 0 16 16"
        width="14"
        height="14"
        aria-hidden={true}
      >
        <path
          fill="currentColor"
          d="M8 1.3 2 4.65v6.7L8 14.7l6-3.35v-6.7L8 1.3Zm0 1.65 4.25 2.35L8 7.65 3.75 5.3 8 2.95Zm-4.5 3.7 3.75 2.08v4.22L3.5 10.87V6.65Zm9 4.22-3.75 2.08V8.73l3.75-2.08v4.22Z"
        />
      </svg>
    )
  }

  // Database / template cylinders (`.sql`, `.ctp`, `.db`, `.sqlite`, `.prisma`)
  if (
    ext === 'sql' ||
    ext === 'ctp' ||
    ext === 'db' ||
    ext === 'sqlite' ||
    ext === 'prisma'
  ) {
    return (
      <svg
        className="tree-file-icon"
        style={{ color: '#c98a63' }}
        viewBox="0 0 16 16"
        width="14"
        height="14"
        aria-hidden={true}
      >
        <ellipse cx="8" cy="3.5" rx="5.25" ry="2" fill="currentColor" />
        <path
          fill="currentColor"
          d="M2.75 5.6C3.7 6.45 5.68 7 8 7s4.3-.55 5.25-1.4v2.3c0 1.1-2.35 2-5.25 2s-5.25-.9-5.25-2V5.6Zm0 4.3c.95.85 2.93 1.4 5.25 1.4s4.3-.55 5.25-1.4v2.3c0 1.1-2.35 2-5.25 2s-5.25-.9-5.25-2V9.9Z"
        />
      </svg>
    )
  }

  // Config / Bulb (`.conf`, `.ini`, `.cfg`, `.env`, `.toml`)
  if (
    ext === 'conf' ||
    ext === 'ini' ||
    ext === 'cfg' ||
    ext === 'toml' ||
    baseName.startsWith('.env')
  ) {
    return (
      <svg
        className="tree-file-icon"
        style={{ color: '#f1c84b' }}
        viewBox="0 0 16 16"
        width="14"
        height="14"
        aria-hidden={true}
      >
        <path
          fill="currentColor"
          d="M8 1.5a4.5 4.5 0 0 0-2.65 8.14c.42.3.65.77.65 1.28v.58h4v-.58c0-.51.23-.98.65-1.28A4.5 4.5 0 0 0 8 1.5ZM6.75 3a3.25 3.25 0 1 1 2.5 5.33c-.64.53-1 1.28-1.06 2.07H7.8c-.06-.79-.42-1.54-1.06-2.07A3.24 3.24 0 0 1 6.75 3ZM6.25 12.75h3.5v1h-3.5v-1Zm.75 1.5h2v.75H7v-.75Z"
        />
      </svg>
    )
  }

  // TypeScript (`.ts`, `.tsx`)
  if (ext === 'ts' || ext === 'tsx') {
    return (
      <svg
        className="tree-file-icon"
        style={{ color: '#3b8eea' }}
        viewBox="0 0 16 16"
        width="14"
        height="14"
        aria-hidden={true}
      >
        <rect
          x="1.5"
          y="2"
          width="13"
          height="12"
          rx="2"
          fill="currentColor"
        />
        <path
          fill="#161b22"
          d="M3.7 6.1h4.1v1.1H6.35v4.3H5.15V7.2H3.7V6.1Zm6.6 5.5c-1.05 0-1.85-.45-2.1-.95l.8-.75c.25.35.75.65 1.3.65.55 0 .9-.22.9-.55 0-.35-.3-.48-1.08-.7-1.05-.28-1.65-.68-1.65-1.55 0-.95.8-1.6 2-1.6.9 0 1.55.3 1.95.78l-.75.78c-.3-.32-.7-.5-1.2-.5-.5 0-.8.2-.8.5 0 .32.3.45 1.1.68 1.05.3 1.63.72 1.63 1.58 0 1.02-.82 1.63-2.1 1.63Z"
        />
      </svg>
    )
  }

  // JavaScript (`.js`, `.jsx`, `.mjs`, `.cjs`)
  if (ext === 'js' || ext === 'jsx' || ext === 'mjs' || ext === 'cjs') {
    return (
      <svg
        className="tree-file-icon"
        style={{ color: '#e8c547' }}
        viewBox="0 0 16 16"
        width="14"
        height="14"
        aria-hidden={true}
      >
        <rect
          x="1.5"
          y="2"
          width="13"
          height="12"
          rx="2"
          fill="currentColor"
        />
        <path
          fill="#161b22"
          d="M6.7 5.8v4.1c0 1.1-.65 1.7-1.68 1.7-.78 0-1.32-.38-1.58-.9l.85-.52c.15.28.38.48.72.48.4 0 .62-.2.62-.75V5.8h1.07Zm3.7 5.8c-1 0-1.72-.45-2.02-1.02l.85-.52c.24.4.62.65 1.15.65.52 0 .85-.24.85-.58 0-.38-.32-.52-1.02-.82-.96-.4-1.56-.82-1.56-1.72 0-.9.72-1.58 1.85-1.58.82 0 1.42.28 1.82.9l-.82.54c-.2-.35-.54-.52-.98-.52-.45 0-.75.24-.75.54 0 .36.28.52.98.82.98.42 1.62.82 1.62 1.74 0 .98-.78 1.57-1.97 1.57Z"
        />
      </svg>
    )
  }

  // JSON / YAML
  if (ext === 'json' || ext === 'jsonc' || ext === 'yml' || ext === 'yaml') {
    const color = ext === 'yml' || ext === 'yaml' ? '#e06c75' : '#d8c254'
    return (
      <svg
        className="tree-file-icon"
        style={{ color }}
        viewBox="0 0 16 16"
        width="14"
        height="14"
        aria-hidden={true}
      >
        <path
          fill="currentColor"
          d="M5.25 2.5C3.9 2.5 3.25 3.2 3.25 4.4v1.85c0 .7-.35 1.1-1 1.1v1.3c.65 0 1 .4 1 1.1v1.85c0 1.2.65 1.9 2 1.9H6v-1.25h-.55c-.55 0-.8-.28-.8-.85V9.55c0-.8-.32-1.3-.95-1.55.63-.25.95-.75.95-1.55V4.6c0-.57.25-.85.8-.85H6V2.5h-.75Zm5.5 0H10v1.25h.55c.55 0 .8.28.8.85v1.85c0 .8.32 1.3.95 1.55-.63.25-.95.75-.95 1.55v1.85c0 .57-.25.85-.8.85H10v1.25h.75c1.35 0 2-.7 2-1.9V9.75c0-.7.35-1.1 1-1.1v-1.3c-.65 0-1-.4-1-1.1V4.4c0-1.2-.65-1.9-2-1.9Z"
        />
      </svg>
    )
  }

  // Stylesheets (`.scss`, `.sass`, `.css`, `.less`)
  if (ext === 'scss' || ext === 'sass' || ext === 'css' || ext === 'less') {
    return (
      <svg
        className="tree-file-icon"
        style={{ color: '#cd6799' }}
        viewBox="0 0 16 16"
        width="14"
        height="14"
        aria-hidden={true}
      >
        <path
          fill="currentColor"
          d="M6.1 2.25 5.45 5.5H2.75v1.35h2.43l-.54 2.7H2v1.35h2.37l-.62 3.1h1.38l.62-3.1h2.7l-.62 3.1h1.38l.62-3.1h2.9V9.55h-2.63l.54-2.7H13.5V5.5h-2.56l.65-3.25h-1.38L9.56 5.5h-2.7l.65-3.25H6.1Zm.49 4.6h2.7l-.54 2.7h-2.7l.54-2.7Z"
        />
      </svg>
    )
  }

  // Markdown (`.md`, `.mdx`)
  if (ext === 'md' || ext === 'mdx') {
    return (
      <svg
        className="tree-file-icon"
        style={{ color: '#519aba' }}
        viewBox="0 0 16 16"
        width="14"
        height="14"
        aria-hidden={true}
      >
        <rect
          x="1"
          y="3"
          width="14"
          height="10"
          rx="1.6"
          fill="none"
          stroke="currentColor"
          strokeWidth="1.4"
        />
        <path
          fill="currentColor"
          d="M3.1 10.5V5.5h1.2l1.45 2.05L7.2 5.5h1.2v5H7.25V7.3L5.75 9.35 4.25 7.3v3.2H3.1Zm8.25 0-2-2.3h1.3V5.5h1.4v2.7h1.3l-2 2.3Z"
        />
      </svg>
    )
  }

  // Rust (`.rs`)
  if (ext === 'rs') {
    return (
      <svg
        className="tree-file-icon"
        style={{ color: '#dea584' }}
        viewBox="0 0 16 16"
        width="14"
        height="14"
        aria-hidden={true}
      >
        <path
          fill="currentColor"
          d="M8 1.5a6.5 6.5 0 1 0 0 13 6.5 6.5 0 0 0 0-13ZM5.2 5h3.1c1.3 0 2.1.65 2.1 1.72 0 .82-.45 1.38-1.22 1.6l1.45 2.68H9.2L7.92 8.48H6.5V11H5.2V5Zm1.3 1.12v1.32h1.65c.56 0 .9-.26.9-.66 0-.4-.34-.66-.9-.66H6.5Z"
        />
      </svg>
    )
  }

  // HTML / XML / Vue / Svelte (`<>`)
  if (
    ext === 'html' ||
    ext === 'htm' ||
    ext === 'xml' ||
    ext === 'vue' ||
    ext === 'svelte'
  ) {
    return (
      <svg
        className="tree-file-icon"
        style={{ color: '#e3623a' }}
        viewBox="0 0 16 16"
        width="14"
        height="14"
        aria-hidden={true}
      >
        <path
          fill="currentColor"
          d="M5.78 4.22a.75.75 0 0 1 0 1.06L3.06 8l2.72 2.72a.75.75 0 1 1-1.06 1.06l-3.25-3.25a.75.75 0 0 1 0-1.06l3.25-3.25a.75.75 0 0 1 1.06 0Zm4.44 0a.75.75 0 0 1 1.06 0l3.25 3.25a.75.75 0 0 1 0 1.06l-3.25 3.25a.75.75 0 1 1-1.06-1.06L12.94 8l-2.72-2.72a.75.75 0 0 1 0-1.06Z"
        />
      </svg>
    )
  }

  // Default document outline icon
  return (
    <svg
      className="tree-file-icon"
      style={{ color: '#8b949e' }}
      viewBox="0 0 16 16"
      width="14"
      height="14"
      aria-hidden={true}
    >
      <path
        fill="currentColor"
        d="M3.75 1.5a1.25 1.25 0 0 0-1.25 1.25v10.5c0 .69.56 1.25 1.25 1.25h8.5c.69 0 1.25-.56 1.25-1.25V5.69a1.25 1.25 0 0 0-.37-.88L9.69 1.37a1.25 1.25 0 0 0-.88-.37H3.75Zm0 1.25h4.75v3c0 .41.34.75.75.75h3v6.75h-8.5V2.75Zm6.25.56 1.69 1.69H10V3.31Z"
      />
    </svg>
  )
}
