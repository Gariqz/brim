import { PROVIDERS, type ProviderDoc } from '../data/providers';

type CategoryFilter = 'all' | ProviderDoc['category'];
type OsTarget = 'windows' | 'macos';

const CATEGORY_OPTIONS: ReadonlyArray<{ id: CategoryFilter; label: string }> = [
  { id: 'all', label: 'All (15)' },
  { id: 'agent', label: 'Agents' },
  { id: 'ide', label: 'IDEs' },
  { id: 'router', label: 'Routers' },
  { id: 'local', label: 'Local' },
];

const CATEGORY_LABEL: Record<ProviderDoc['category'], string> = {
  agent: 'Agent',
  ide: 'IDE',
  router: 'Router',
  local: 'Local',
};

function detectDefaultOs(): OsTarget {
  if (typeof navigator === 'undefined') {
    return 'windows';
  }
  return /Mac OS X|Macintosh/i.test(navigator.userAgent) ? 'macos' : 'windows';
}

function createSvgIcon(kind: 'search' | 'copy' | 'check'): SVGSVGElement {
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  svg.setAttribute('viewBox', '0 0 16 16');
  svg.setAttribute('width', '14');
  svg.setAttribute('height', '14');
  svg.setAttribute('fill', 'none');
  svg.setAttribute('stroke', 'currentColor');
  svg.setAttribute('stroke-width', '1.5');
  svg.setAttribute('stroke-linecap', 'round');
  svg.setAttribute('stroke-linejoin', 'round');
  svg.setAttribute('aria-hidden', 'true');

  if (kind === 'search') {
    const circle = document.createElementNS(ns, 'circle');
    circle.setAttribute('cx', '7');
    circle.setAttribute('cy', '7');
    circle.setAttribute('r', '4.75');
    const line = document.createElementNS(ns, 'path');
    line.setAttribute('d', 'M10.6 10.6L14 14');
    svg.append(circle, line);
    return svg;
  }

  if (kind === 'check') {
    const path = document.createElementNS(ns, 'path');
    path.setAttribute('d', 'M3.2 8.4L6.4 11.6L12.8 4.8');
    svg.append(path);
    return svg;
  }

  const back = document.createElementNS(ns, 'rect');
  back.setAttribute('x', '5.5');
  back.setAttribute('y', '5.5');
  back.setAttribute('width', '8');
  back.setAttribute('height', '8');
  back.setAttribute('rx', '1.5');
  const front = document.createElementNS(ns, 'path');
  front.setAttribute('d', 'M10.5 5.5V3.75A1.25 1.25 0 0 0 9.25 2.5H3.75A1.25 1.25 0 0 0 2.5 3.75V9.25A1.25 1.25 0 0 0 3.75 10.5H5.5');
  svg.append(back, front);
  return svg;
}

async function copyText(value: string): Promise<boolean> {
  try {
    if (typeof navigator !== 'undefined' && navigator.clipboard && navigator.clipboard.writeText) {
      await navigator.clipboard.writeText(value);
      return true;
    }
  } catch {
    // Fall back to execCommand when clipboard permission is unavailable.
  }

  if (typeof document === 'undefined') {
    return false;
  }

  const area = document.createElement('textarea');
  area.value = value;
  area.setAttribute('readonly', '');
  area.style.position = 'fixed';
  area.style.opacity = '0';
  area.style.pointerEvents = 'none';
  document.body.appendChild(area);
  area.select();
  let ok = false;
  try {
    ok = document.execCommand('copy');
  } catch {
    ok = false;
  }
  document.body.removeChild(area);
  return ok;
}

function matchesFilter(provider: ProviderDoc, category: CategoryFilter, query: string): boolean {
  if (category !== 'all' && provider.category !== category) {
    return false;
  }
  if (!query) {
    return true;
  }
  const haystack = [
    provider.id,
    provider.name,
    provider.shortCode,
    CATEGORY_LABEL[provider.category],
    ...provider.authMethods,
    ...provider.windowsTracked,
    ...provider.windowsSources,
    ...provider.macosSources,
    provider.endpointSummary,
    provider.notes,
  ]
    .join(' ')
    .toLowerCase();
  return haystack.includes(query);
}

export function mountProviderExplorer(container: HTMLElement): () => void {
  let activeCategory: CategoryFilter = 'all';
  let searchQuery = '';
  let osTarget: OsTarget = detectDefaultOs();
  let selectedId = PROVIDERS[0]?.id ?? 'antigravity';

  const cleanups: Array<() => void> = [];
  const copyTimers = new Map<HTMLButtonElement, number>();

  const registerListener = <K extends keyof HTMLElementEventMap>(
    el: HTMLElement,
    type: K,
    handler: (ev: HTMLElementEventMap[K]) => void,
  ): void => {
    el.addEventListener(type, handler);
    cleanups.push(() => el.removeEventListener(type, handler));
  };

  const clearCopyTimers = (): void => {
    for (const timer of copyTimers.values()) {
      window.clearTimeout(timer);
    }
    copyTimers.clear();
  };

  const shell = document.createElement('div');
  shell.className = 'pe-shell';

  const controls = document.createElement('div');
  controls.className = 'pe-controls';

  const filtersWrap = document.createElement('div');
  filtersWrap.className = 'pe-filters pill-group';
  filtersWrap.setAttribute('role', 'group');
  filtersWrap.setAttribute('aria-label', 'Filter providers by category');

  const categoryButtons = new Map<CategoryFilter, HTMLButtonElement>();
  for (const option of CATEGORY_OPTIONS) {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'pill-btn';
    btn.textContent = option.label;
    btn.setAttribute('aria-pressed', option.id === activeCategory ? 'true' : 'false');
    if (option.id === activeCategory) {
      btn.classList.add('is-active');
    }
    registerListener(btn, 'click', () => {
      if (activeCategory === option.id) {
        return;
      }
      activeCategory = option.id;
      syncControlStates();
      renderBody();
    });
    categoryButtons.set(option.id, btn);
    filtersWrap.append(btn);
  }

  const searchBox = document.createElement('div');
  searchBox.className = 'pe-search-wrap';
  const searchIcon = createSvgIcon('search');
  const searchInput = document.createElement('input');
  searchInput.type = 'search';
  searchInput.className = 'pe-search';
  searchInput.placeholder = 'Filter providers or paths...';
  searchInput.setAttribute('aria-label', 'Filter providers or paths');
  searchBox.append(searchIcon, searchInput);

  registerListener(searchInput, 'input', () => {
    searchQuery = searchInput.value.trim().toLowerCase();
    renderBody();
  });

  const osSwitch = document.createElement('div');
  osSwitch.className = 'pe-os-switch pill-group';
  osSwitch.setAttribute('role', 'group');
  osSwitch.setAttribute('aria-label', 'Credential path platform');

  const osButtons = new Map<OsTarget, HTMLButtonElement>();
  const osOptions: ReadonlyArray<{ id: OsTarget; label: string }> = [
    { id: 'windows', label: 'Windows' },
    { id: 'macos', label: 'macOS' },
  ];
  for (const option of osOptions) {
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'pill-btn';
    btn.textContent = option.label;
    btn.setAttribute('aria-pressed', option.id === osTarget ? 'true' : 'false');
    if (option.id === osTarget) {
      btn.classList.add('is-active');
    }
    registerListener(btn, 'click', () => {
      if (osTarget === option.id) {
        return;
      }
      osTarget = option.id;
      syncControlStates();
      renderDetail();
    });
    osButtons.set(option.id, btn);
    osSwitch.append(btn);
  }

  controls.append(filtersWrap, searchBox, osSwitch);

  const layout = document.createElement('div');
  layout.className = 'pe-layout';

  const grid = document.createElement('div');
  grid.className = 'pe-grid';
  grid.setAttribute('role', 'list');
  grid.setAttribute('aria-label', 'Supported providers');

  const detail = document.createElement('aside');
  detail.className = 'pe-detail';
  detail.setAttribute('aria-live', 'polite');

  layout.append(grid, detail);
  shell.append(controls, layout);

  const syncControlStates = (): void => {
    for (const [id, btn] of categoryButtons.entries()) {
      const active = id === activeCategory;
      btn.classList.toggle('is-active', active);
      btn.setAttribute('aria-pressed', active ? 'true' : 'false');
    }
    for (const [id, btn] of osButtons.entries()) {
      const active = id === osTarget;
      btn.classList.toggle('is-active', active);
      btn.setAttribute('aria-pressed', active ? 'true' : 'false');
    }
  };

  const resetFilters = (): void => {
    activeCategory = 'all';
    searchQuery = '';
    searchInput.value = '';
    syncControlStates();
    renderBody();
  };

  const createEmptyBlock = (message: string): HTMLDivElement => {
    const empty = document.createElement('div');
    empty.className = 'pe-empty';
    const text = document.createElement('p');
    text.textContent = message;
    const resetBtn = document.createElement('button');
    resetBtn.type = 'button';
    resetBtn.className = 'pill-btn';
    resetBtn.textContent = 'Reset filters';
    resetBtn.addEventListener('click', resetFilters);
    empty.append(text, resetBtn);
    return empty;
  };

  const getFilteredProviders = (): ProviderDoc[] =>
    PROVIDERS.filter((provider) => matchesFilter(provider, activeCategory, searchQuery));

  const renderGrid = (filtered: ProviderDoc[]): void => {
    grid.replaceChildren();

    if (filtered.length === 0) {
      grid.append(createEmptyBlock('No providers match the current category or search filter.'));
      return;
    }

    for (const provider of filtered) {
      const isSelected = provider.id === selectedId;
      const card = document.createElement('button');
      card.type = 'button';
      card.className = isSelected ? 'pe-card is-selected' : 'pe-card';
      card.setAttribute('aria-pressed', isSelected ? 'true' : 'false');

      const head = document.createElement('div');
      head.className = 'pe-card-head';

      const logo = document.createElement('img');
      logo.className = 'pe-card-logo';
      logo.src = provider.logoPath;
      logo.alt = '';
      logo.width = 24;
      logo.height = 24;
      logo.loading = 'lazy';

      const title = document.createElement('span');
      title.className = 'pe-card-title';
      title.textContent = provider.name;

      const code = document.createElement('span');
      code.className = 'pe-card-code';
      code.textContent = provider.shortCode;

      head.append(logo, title, code);

      const tags = document.createElement('div');
      tags.className = 'pe-card-tags';

      const catTag = document.createElement('span');
      catTag.className = 'pe-tag';
      catTag.textContent = CATEGORY_LABEL[provider.category];
      tags.append(catTag);

      const previewWindows = provider.windowsTracked.slice(0, 2);
      for (const winLabel of previewWindows) {
        const tag = document.createElement('span');
        tag.className = 'pe-tag';
        tag.textContent = winLabel;
        tags.append(tag);
      }
      if (provider.windowsTracked.length > 2) {
        const more = document.createElement('span');
        more.className = 'pe-tag';
        more.textContent = `+${provider.windowsTracked.length - 2}`;
        tags.append(more);
      }

      card.append(head, tags);
      card.addEventListener('click', () => {
        if (selectedId === provider.id) {
          return;
        }
        selectedId = provider.id;
        renderBody();
      });

      grid.append(card);
    }
  };

  const renderDetail = (): void => {
    clearCopyTimers();
    detail.replaceChildren();

    const filtered = getFilteredProviders();
    const activeProvider = filtered.find((p) => p.id === selectedId) ?? filtered[0];

    if (!activeProvider) {
      detail.append(createEmptyBlock('Select another category or clear your search to inspect provider paths.'));
      return;
    }

    const head = document.createElement('div');
    head.className = 'pe-detail-head';

    const logo = document.createElement('img');
    logo.className = 'pe-card-logo';
    logo.src = activeProvider.logoPath;
    logo.alt = '';
    logo.width = 28;
    logo.height = 28;

    const headMeta = document.createElement('div');
    const title = document.createElement('h3');
    title.textContent = activeProvider.name;
    const subMeta = document.createElement('div');
    subMeta.className = 'pe-card-tags';
    const codeChip = document.createElement('span');
    codeChip.className = 'pe-card-code';
    codeChip.textContent = `${activeProvider.shortCode} · ${activeProvider.id}`;
    const categoryChip = document.createElement('span');
    categoryChip.className = 'pe-tag';
    categoryChip.textContent = CATEGORY_LABEL[activeProvider.category];
    subMeta.append(codeChip, categoryChip);
    headMeta.append(title, subMeta);

    head.append(logo, headMeta);
    detail.append(head);

    const authSection = document.createElement('section');
    authSection.className = 'pe-detail-section';
    const authHeading = document.createElement('h4');
    authHeading.textContent = 'Authentication methods';
    const authList = document.createElement('ul');
    authList.className = 'pe-windows-list';
    for (const method of activeProvider.authMethods) {
      const li = document.createElement('li');
      li.className = 'pe-tag';
      li.textContent = method;
      authList.append(li);
    }
    authSection.append(authHeading, authList);

    const windowsSection = document.createElement('section');
    windowsSection.className = 'pe-detail-section';
    const windowsHeading = document.createElement('h4');
    windowsHeading.textContent = 'Tracked quota windows';
    const windowsList = document.createElement('ul');
    windowsList.className = 'pe-windows-list';
    for (const winName of activeProvider.windowsTracked) {
      const li = document.createElement('li');
      li.className = 'pe-tag';
      li.textContent = winName;
      windowsList.append(li);
    }
    windowsSection.append(windowsHeading, windowsList);

    const sourcesSection = document.createElement('section');
    sourcesSection.className = 'pe-detail-section';
    const sourcesHeading = document.createElement('h4');
    sourcesHeading.textContent =
      osTarget === 'windows'
        ? 'Windows read-only credential sources'
        : 'macOS read-only credential sources';
    const pathList = document.createElement('ul');
    pathList.className = 'pe-path-list';

    const sources = osTarget === 'windows' ? activeProvider.windowsSources : activeProvider.macosSources;
    for (const sourcePath of sources) {
      const item = document.createElement('li');
      item.className = 'pe-path-chip';

      const codeEl = document.createElement('code');
      codeEl.textContent = sourcePath;

      const copyBtn = document.createElement('button');
      copyBtn.type = 'button';
      copyBtn.className = 'pe-copy-btn';
      copyBtn.setAttribute('aria-label', `Copy path ${sourcePath}`);

      const setCopyButtonContent = (copied: boolean): void => {
        copyBtn.replaceChildren();
        const icon = createSvgIcon(copied ? 'check' : 'copy');
        const label = document.createElement('span');
        label.textContent = copied ? 'Copied' : 'Copy';
        copyBtn.append(icon, label);
        copyBtn.dataset.copied = copied ? 'true' : 'false';
      };

      setCopyButtonContent(false);

      copyBtn.addEventListener('click', () => {
        void copyText(sourcePath).then((ok) => {
          if (!ok) {
            return;
          }
          const existingTimer = copyTimers.get(copyBtn);
          if (existingTimer !== undefined) {
            window.clearTimeout(existingTimer);
          }
          setCopyButtonContent(true);
          const nextTimer = window.setTimeout(() => {
            copyTimers.delete(copyBtn);
            setCopyButtonContent(false);
          }, 1800);
          copyTimers.set(copyBtn, nextTimer);
        });
      });

      item.append(codeEl, copyBtn);
      pathList.append(item);
    }
    sourcesSection.append(sourcesHeading, pathList);

    const endpointSection = document.createElement('section');
    endpointSection.className = 'pe-detail-section';
    const endpointHeading = document.createElement('h4');
    endpointHeading.textContent = 'Endpoint & protocol';
    const endpointCopy = document.createElement('p');
    endpointCopy.textContent = activeProvider.endpointSummary;
    endpointSection.append(endpointHeading, endpointCopy);

    const notesSection = document.createElement('section');
    notesSection.className = 'pe-detail-section';
    const notesHeading = document.createElement('h4');
    notesHeading.textContent = 'Discovery & fallback behavior';
    const notesCopy = document.createElement('p');
    notesCopy.textContent = activeProvider.notes;
    notesSection.append(notesHeading, notesCopy);

    detail.append(authSection, windowsSection, sourcesSection, endpointSection, notesSection);
  };

  const renderBody = (): void => {
    const filtered = getFilteredProviders();
    if (filtered.length > 0 && !filtered.some((p) => p.id === selectedId)) {
      selectedId = filtered[0].id;
    }
    renderGrid(filtered);
    renderDetail();
  };

  renderBody();
  container.replaceChildren(shell);

  return () => {
    clearCopyTimers();
    for (const cleanup of cleanups) {
      cleanup();
    }
    cleanups.length = 0;
    container.replaceChildren();
  };
}
