import { RELEASE_INFO } from '../data/releases';

function createBrimMarkSvg(): SVGSVGElement {
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  svg.setAttribute('viewBox', '0 0 64 64');
  svg.setAttribute('width', '24');
  svg.setAttribute('height', '24');
  svg.setAttribute('fill', 'none');
  svg.setAttribute('aria-hidden', 'true');
  svg.classList.add('brand-mark');

  const arc = document.createElementNS(ns, 'path');
  arc.setAttribute('d', 'M11 20C18 12.5 46 12.5 53 20');
  arc.setAttribute('stroke', 'currentColor');
  arc.setAttribute('stroke-width', '5.5');
  arc.setAttribute('stroke-linecap', 'round');

  const leftBar = document.createElementNS(ns, 'rect');
  leftBar.setAttribute('x', '14');
  leftBar.setAttribute('y', '29');
  leftBar.setAttribute('width', '8.5');
  leftBar.setAttribute('height', '24');
  leftBar.setAttribute('rx', '4.25');
  leftBar.setAttribute('fill', 'currentColor');
  leftBar.setAttribute('fill-opacity', '0.88');

  const centerBar = document.createElementNS(ns, 'rect');
  centerBar.setAttribute('x', '27.75');
  centerBar.setAttribute('y', '21');
  centerBar.setAttribute('width', '8.5');
  centerBar.setAttribute('height', '32');
  centerBar.setAttribute('rx', '4.25');
  centerBar.setAttribute('fill', 'currentColor');

  const rightBar = document.createElementNS(ns, 'rect');
  rightBar.setAttribute('x', '41.5');
  rightBar.setAttribute('y', '36');
  rightBar.setAttribute('width', '8.5');
  rightBar.setAttribute('height', '17');
  rightBar.setAttribute('rx', '4.25');
  rightBar.setAttribute('fill', 'currentColor');
  rightBar.setAttribute('fill-opacity', '0.62');

  svg.append(arc, leftBar, centerBar, rightBar);
  return svg;
}

function createBurgerIcon(open: boolean): SVGSVGElement {
  const ns = 'http://www.w3.org/2000/svg';
  const svg = document.createElementNS(ns, 'svg');
  svg.setAttribute('viewBox', '0 0 20 20');
  svg.setAttribute('width', '18');
  svg.setAttribute('height', '18');
  svg.setAttribute('fill', 'none');
  svg.setAttribute('stroke', 'currentColor');
  svg.setAttribute('stroke-width', '1.5');
  svg.setAttribute('stroke-linecap', 'round');
  svg.setAttribute('aria-hidden', 'true');

  const path = document.createElementNS(ns, 'path');
  path.setAttribute(
    'd',
    open ? 'M5 5L15 15M15 5L5 15' : 'M3.5 5.5H16.5M3.5 10H16.5M3.5 14.5H16.5',
  );
  svg.append(path);
  return svg;
}

export interface HeaderHandle {
  element: HTMLElement;
  setActivePath: (pathname: string) => void;
  destroy: () => void;
}

export function createHeader(onNavigate: (target: string) => void): HeaderHandle {
  let menuOpen = false;
  const cleanups: Array<() => void> = [];

  const header = document.createElement('header');
  header.className = 'site-header';

  const inner = document.createElement('div');
  inner.className = 'container site-header-inner';

  const brand = document.createElement('a');
  brand.className = 'brand-link';
  brand.href = '/';
  const brandName = document.createElement('span');
  brandName.textContent = 'Brim';
  const versionBadge = document.createElement('span');
  versionBadge.className = 'brand-version';
  versionBadge.textContent = RELEASE_INFO.version;
  brand.append(createBrimMarkSvg(), brandName, versionBadge);

  const nav = document.createElement('nav');
  nav.className = 'site-nav';
  nav.setAttribute('aria-label', 'Primary');

  const navEntries: ReadonlyArray<{ label: string; href: string; match: 'home' | 'docs' | 'hash' }> = [
    { label: 'Showcase', href: '/#showcase', match: 'hash' },
    { label: 'Benchmarks', href: '/#benchmarks', match: 'hash' },
    { label: 'Providers', href: '/#providers', match: 'hash' },
    { label: 'Docs', href: '/docs', match: 'docs' },
  ];

  const navLinks: Array<{ el: HTMLAnchorElement; match: 'home' | 'docs' | 'hash' }> = [];

  for (const item of navEntries) {
    const a = document.createElement('a');
    a.className = 'site-nav-link';
    a.href = item.href;
    a.textContent = item.label;
    navLinks.push({ el: a, match: item.match });
    nav.append(a);
  }

  const actions = document.createElement('div');
  actions.className = 'site-nav-actions';

  const ghLink = document.createElement('a');
  ghLink.className = 'site-nav-link';
  ghLink.href = RELEASE_INFO.repoUrl;
  ghLink.target = '_blank';
  ghLink.rel = 'noopener noreferrer';
  ghLink.textContent = 'GitHub';

  const dlCta = document.createElement('a');
  dlCta.className = 'btn-primary site-nav-cta';
  dlCta.href = '/#download';
  dlCta.textContent = 'Download';

  actions.append(ghLink, dlCta);

  const toggleBtn = document.createElement('button');
  toggleBtn.type = 'button';
  toggleBtn.className = 'site-nav-toggle';
  toggleBtn.setAttribute('aria-expanded', 'false');
  toggleBtn.setAttribute('aria-controls', 'site-mobile-menu');
  toggleBtn.setAttribute('aria-label', 'Toggle navigation menu');
  toggleBtn.append(createBurgerIcon(false));

  const mobileMenu = document.createElement('nav');
  mobileMenu.id = 'site-mobile-menu';
  mobileMenu.className = 'site-mobile-menu';
  mobileMenu.setAttribute('aria-label', 'Mobile navigation');

  const mobileLinks: ReadonlyArray<{ label: string; href: string; external?: boolean }> = [
    { label: 'Showcase', href: '/#showcase' },
    { label: '15 Providers', href: '/#providers' },
    { label: 'Benchmarks', href: '/#benchmarks' },
    { label: 'Install Brim', href: '/#download' },
    { label: 'Documentation', href: '/docs' },
    { label: 'GitHub Releases', href: RELEASE_INFO.releaseUrl, external: true },
  ];

  for (const item of mobileLinks) {
    const a = document.createElement('a');
    a.href = item.href;
    a.textContent = item.label;
    if (item.external) {
      a.target = '_blank';
      a.rel = 'noopener noreferrer';
    }
    mobileMenu.append(a);
  }

  inner.append(brand, nav, actions, toggleBtn);
  header.append(inner, mobileMenu);

  const closeMenu = (): void => {
    if (!menuOpen) {
      return;
    }
    menuOpen = false;
    mobileMenu.classList.remove('is-open');
    toggleBtn.setAttribute('aria-expanded', 'false');
    toggleBtn.replaceChildren(createBurgerIcon(false));
  };

  const onToggleClick = (): void => {
    menuOpen = !menuOpen;
    mobileMenu.classList.toggle('is-open', menuOpen);
    toggleBtn.setAttribute('aria-expanded', menuOpen ? 'true' : 'false');
    toggleBtn.replaceChildren(createBurgerIcon(menuOpen));
  };
  toggleBtn.addEventListener('click', onToggleClick);
  cleanups.push(() => toggleBtn.removeEventListener('click', onToggleClick));

  const onHeaderClick = (ev: MouseEvent): void => {
    const target = ev.target as HTMLElement | null;
    const anchor = target?.closest<HTMLAnchorElement>('a');
    if (!anchor) {
      return;
    }
    if (anchor.target === '_blank' || ev.metaKey || ev.ctrlKey || ev.shiftKey || ev.altKey) {
      closeMenu();
      return;
    }
    const href = anchor.getAttribute('href');
    if (!href || href.startsWith('http')) {
      return;
    }
    ev.preventDefault();
    closeMenu();
    onNavigate(href);
  };
  header.addEventListener('click', onHeaderClick);
  cleanups.push(() => header.removeEventListener('click', onHeaderClick));

  return {
    element: header,
    setActivePath(pathname: string): void {
      const isDocs = pathname === '/docs' || pathname.startsWith('/docs/');
      for (const item of navLinks) {
        const active = item.match === 'docs' && isDocs;
        item.el.classList.toggle('is-active', active);
        if (active) {
          item.el.setAttribute('aria-current', 'page');
        } else {
          item.el.removeAttribute('aria-current');
        }
      }
      closeMenu();
    },
    destroy(): void {
      for (const fn of cleanups) {
        fn();
      }
      cleanups.length = 0;
    },
  };
}
