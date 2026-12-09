export interface ReleaseInfo {
  version: string;
  repoUrl: string;
  releaseUrl: string;
  windowsSetupUrl: string;
  windowsZipUrl: string;
  macosDmgUrl: string;
  checksumsUrl: string;
  windowsPsCommand: string;
  macosShCommand: string;
}

export const RELEASE_INFO: ReleaseInfo = {
  version: 'v0.3.0',
  repoUrl: 'https://github.com/Gariqz/brim',
  releaseUrl: 'https://github.com/Gariqz/brim/releases/tag/v0.3.0',
  windowsSetupUrl: 'https://github.com/Gariqz/brim/releases/download/v0.3.0/Brim-Setup-x64.exe',
  windowsZipUrl: 'https://github.com/Gariqz/brim/releases/download/v0.3.0/Brim-Windows-x64.zip',
  macosDmgUrl: 'https://github.com/Gariqz/brim/releases/download/v0.3.0/Brim-macOS-Universal.dmg',
  checksumsUrl: 'https://github.com/Gariqz/brim/releases/download/v0.3.0/SHA256SUMS.txt',
  windowsPsCommand: 'irm https://raw.githubusercontent.com/Gariqz/brim/main/scripts/install-windows.ps1 | iex',
  macosShCommand: 'curl -fsSL https://raw.githubusercontent.com/Gariqz/brim/main/scripts/install-macos.sh | bash',
};

export const RELEASE: ReleaseInfo = RELEASE_INFO;
