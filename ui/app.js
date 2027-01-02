'use strict';

(() => {
  const invoke = (cmd, args = {}) => {
    if (window.__TAURI__?.core?.invoke) {
      return window.__TAURI__.core.invoke(cmd, args);
    }
    return Promise.reject(new Error('Tauri runtime not available'));
  };

  const I18N = {
    en: {
      welcomeTitle: 'Welcome to MediaSource',
      welcomeSub: 'Your unified Rust launcher for media overlays and real-time watch & listen parties.',
      welcomeSkip: 'Skip to Launcher',
      welcomeInstall: 'Install Selected & Continue',
      navHome: 'Library',
      navInstalled: 'Installed',
      navSettings: 'Settings',
      checkUpdates: 'Check updates',
      checking: 'Checking...',
      allServices: 'MediaSource Services',
      installedServices: 'Installed',
      notInstalledServices: 'Not Installed',
      settingsTitle: 'Hub Settings & Environment',
      launchInHubLabel: 'Open services in browser-style tabs inside MediaSource',
      launchInHubSub: 'Keep multiple services open simultaneously as tabs inside this window instead of spawning separate windows.',
      tabHub: 'Hub',
      autoLaunchLabel: 'Auto-launch service on startup',
      autoLaunchSub: 'Automatically open the chosen service immediately when MediaSource starts.',
      autoLaunchNone: 'None (stay in Hub)',
      backToHub: '← Back to Hub',
      appsDirLabel: 'Portable Apps Folder',
      openFolder: 'Open Folder',
      installUpdate: 'Install / Update',
      onboardingLabel: 'Welcome Setup Screen',
      onboardingSub: 'Show the first-run service installer again.',
      openWelcome: 'Open Welcome',
      badgeInstalled: 'Installed',
      badgeExternal: 'Linked Local',
      badgeUpdate: 'Update Available',
      badgeAvailable: 'Available',
      badgeSoon: 'Coming Soon',
      btnLaunch: 'Launch',
      btnInstall: 'Install',
      btnUpdate: 'Update',
      btnUninstall: 'Uninstall',
      btnComingSoon: 'In Development',
      notInstalled: 'Not installed',
      foundInstalled: 'Installed',
      updatesChecked: 'All services are up to date!',
      updatesFoundCount: 'Updates available ({n})!',
      updateHubBtn: '↑ Update MediaSource',
      hubUpToDate: 'MediaSource is up to date',
      hubUpdateAvail: 'New MediaSource build available!',
      appsDesc: {
        'tiktok-scroller': {
          desc: 'Zero-lag TikTok Collection Scroller with DoomScroll PiP overlay, Lock & Dynamic Opacity, Grid View, Photo Carousels, and Account Sync.',
          tags: ['Collections', 'DoomScroll PiP', 'Dynamic Opacity', 'Account Sync'],
          icon: 'TT',
        },
        'youtube-pip': {
          desc: 'Borderless YouTube PiP overlay with embedded feed, instant search, Lock mode, and global hotkeys for multitasking & gaming.',
          tags: ['YouTube PiP', 'Embedded Feed', 'Search', 'Hotkeys'],
          icon: 'YT',
        },
        'watch-together': {
          desc: 'Watch movies and TV series with a friend in real time with frame-accurate sync, private rooms, and clean dark cinema UI.',
          tags: ['Movies & Series', 'Real-Time Sync', 'Private Rooms'],
          icon: 'WT',
        },
        'listen-together': {
          desc: 'Listen to music together with a friend in real time with synchronized playback, shared queue, and lightweight mini-player.',
          tags: ['Music Sync', 'Shared Queue', 'Mini Overlay'],
          icon: 'LT',
        },
      },
    },
    ru: {
      welcomeTitle: 'Добро пожаловать в MediaSource',
      welcomeSub: 'Единый Rust-лаунчер для медиа-оверлеев и совместного просмотра фильмов и музыки с друзьями.',
      welcomeSkip: 'Перейти в лаунчер',
      welcomeInstall: 'Установить выбранное',
      navHome: 'Библиотека',
      navInstalled: 'Установленные',
      navSettings: 'Настройки',
      checkUpdates: 'Проверить обновления',
      checking: 'Проверка...',
      allServices: 'Сервисы MediaSource',
      installedServices: 'Установленные',
      notInstalledServices: 'Не установленные',
      settingsTitle: 'Настройки хаба и окружения',
      launchInHubLabel: 'Открывать сервисы во вкладках внутри MediaSource',
      launchInHubSub: 'Позволяет держать сразу несколько сервисов открытыми во вкладках как в браузере, не плодя лишние окна.',
      tabHub: 'Хаб',
      autoLaunchLabel: 'Автозапуск сервиса при старте',
      autoLaunchSub: 'Автоматически открывать выбранный сервис сразу при запуске MediaSource.',
      autoLaunchNone: 'Не запускать (остаться в хабе)',
      backToHub: '← В лаунчер',
      appsDirLabel: 'Портативная папка приложений',
      openFolder: 'Открыть папку',
      installUpdate: 'Установить / Обновить',
      onboardingLabel: 'Приветственный экран',
      onboardingSub: 'Показать стартовое окно выбора и установки сервисов заново.',
      openWelcome: 'Открыть приветствие',
      badgeInstalled: 'Установлено',
      badgeExternal: 'Подхвачено локально',
      badgeUpdate: 'Доступно обновление',
      badgeAvailable: 'Доступно',
      badgeSoon: 'Скоро',
      btnLaunch: 'Запустить',
      btnInstall: 'Скачать и установить',
      btnUpdate: 'Обновить',
      btnUninstall: 'Удалить',
      btnComingSoon: 'В разработке',
      notInstalled: 'Не установлено',
      foundInstalled: 'Установлено',
      updatesChecked: 'Все сервисы обновлены до последней версии!',
      updatesFoundCount: 'Доступны обновления ({n})!',
      updateHubBtn: '↑ Обновить MediaSource',
      hubUpToDate: 'MediaSource обновлен до последней версии',
      hubUpdateAvail: 'Доступна новая сборка MediaSource!',
      appsDesc: {
        'tiktok-scroller': {
          desc: 'Быстрый просмотрщик коллекций TikTok без лагов с DoomScroll PiP, режимом Lock, Dynamic Opacity, сеткой превью и синхронизацией аккаунта.',
          tags: ['Коллекции', 'DoomScroll PiP', 'Dynamic Opacity', 'Аккаунт TikTok'],
          icon: 'TT',
        },
        'youtube-pip': {
          desc: 'Безрамочный PiP-оверлей для YouTube со встроенной лентой, поиском внутри приложения, режимом Lock и глобальными биндами.',
          tags: ['YouTube PiP', 'Встроенная лента', 'Поиск', 'Бинды'],
          icon: 'YT',
        },
        'watch-together': {
          desc: 'Совместный просмотр фильмов и сериалов с другом в реальном времени: точная синхронизация, приватные комнаты и темный кинотеатр.',
          tags: ['Фильмы и сериалы', 'Синхронизация', 'Приватные комнаты'],
          icon: 'WT',
        },
        'listen-together': {
          desc: 'Совместное прослушивание музыки с другом в реальном времени: общая очередь треков, синхронное воспроизведение и мини-плеер.',
          tags: ['Музыка вместе', 'Общая очередь', 'Мини-плеер'],
          icon: 'LT',
        },
      },
    },
  };

  const SERVICE_THEMES = {
    'tiktok-scroller': {
      accent: '#fe2c55',
      accent2: '#25f4ee',
      rgb: '254, 44, 85',
      rgb2: '37, 244, 238',
    },
    'youtube-pip': {
      accent: '#ff0033',
      accent2: '#ff6b4a',
      rgb: '255, 0, 51',
      rgb2: '255, 107, 74',
    },
    'watch-together': {
      accent: '#7c5cff',
      accent2: '#c084fc',
      rgb: '124, 92, 255',
      rgb2: '192, 132, 252',
    },
    'listen-together': {
      accent: '#1ed760',
      accent2: '#25f4ee',
      rgb: '30, 215, 96',
      rgb2: '37, 244, 238',
    },
  };

  const SERVICE_ICONS = {
    'tiktok-scroller': 'icons/tiktok-scroller.png',
    'youtube-pip': 'icons/youtube-pip.png',
    'watch-together': 'icons/watch-together.png',
    'listen-together': 'icons/listen-together.png',
  };

  function createServiceIconEl(appId, fallbackText, className = 'app-icon-img') {
    const src = SERVICE_ICONS[appId];
    if (src) {
      const img = document.createElement('img');
      img.className = className;
      img.src = src;
      img.alt = '';
      img.draggable = false;
      return img;
    }
    const span = document.createElement('span');
    span.textContent = fallbackText || 'MS';
    return span;
  }

  let lang = localStorage.getItem('ms_lang') === 'ru' ? 'ru' : 'en';
  let hubState = null;
  let activeView = 'home';
  let selectedAppId = 'tiktok-scroller';
  const openTabs = []; // [{ id, appId, title, url, iframe }]
  let activeTabId = 'hub';
  let tabSeq = 0;

  function applyThemeVars(appId) {
    const th = SERVICE_THEMES[appId] || SERVICE_THEMES['tiktok-scroller'];
    const root = document.documentElement.style;
    root.setProperty('--accent', th.accent);
    root.setProperty('--accent-2', th.accent2);
    root.setProperty('--accent-rgb', th.rgb);
    root.setProperty('--accent2-rgb', th.rgb2);
  }

  function switchServiceWithWave(appId, clickEvent) {
    const changed = selectedAppId !== appId;
    selectedAppId = appId;
    const x = clickEvent ? clickEvent.clientX : window.innerWidth / 2;
    const y = clickEvent ? clickEvent.clientY : window.innerHeight / 2;
    const maxR = Math.ceil(Math.hypot(Math.max(x, window.innerWidth - x), Math.max(y, window.innerHeight - y)));

    const root = document.documentElement.style;
    root.setProperty('--wave-x', `${x}px`);
    root.setProperty('--wave-y', `${y}px`);
    root.setProperty('--wave-r', `${maxR}px`);

    const commit = () => {
      applyThemeVars(appId);
      renderHero();
      renderGrid();
    };

    if (changed && typeof document.startViewTransition === 'function') {
      document.startViewTransition(commit);
    } else {
      commit();
    }
  }

  const t = (key) => I18N[lang][key] ?? I18N.en[key] ?? key;

  const el = {
    hubVersionBadge: document.getElementById('hubVersionBadge'),
    hubSelfUpdateBtn: document.getElementById('hubSelfUpdateBtn'),
    settingsUpdateHubBtn: document.getElementById('settingsUpdateHubBtn'),
    hubUpdateStatusText: document.getElementById('hubUpdateStatusText'),
    hubHomeTab: document.getElementById('hubHomeTab'),
    openTabsList: document.getElementById('openTabsList'),
    newTabBtn: document.getElementById('newTabBtn'),
    tabsViewport: document.getElementById('tabsViewport'),
    launchInHubToggle: document.getElementById('launchInHubToggle'),
    autoLaunchSelect: document.getElementById('autoLaunchSelect'),
    welcomeView: document.getElementById('welcomeView'),
    welcomeAppList: document.getElementById('welcomeAppList'),
    welcomeSkipBtn: document.getElementById('welcomeSkipBtn'),
    welcomeInstallBtn: document.getElementById('welcomeInstallBtn'),
    libraryView: document.getElementById('libraryView'),
    settingsView: document.getElementById('settingsView'),
    heroGlow: document.getElementById('heroGlow'),
    heroBadges: document.getElementById('heroBadges'),
    heroTitle: document.getElementById('heroTitle'),
    heroDesc: document.getElementById('heroDesc'),
    heroTags: document.getElementById('heroTags'),
    heroActions: document.getElementById('heroActions'),
    installedGroup: document.getElementById('installedGroup'),
    installedCountMeta: document.getElementById('installedCountMeta'),
    installedGrid: document.getElementById('installedGrid'),
    appsDivider: document.getElementById('appsDivider'),
    notInstalledGroup: document.getElementById('notInstalledGroup'),
    notInstalledCountMeta: document.getElementById('notInstalledCountMeta'),
    notInstalledGrid: document.getElementById('notInstalledGrid'),
    checkUpdatesBtn: document.getElementById('checkUpdatesBtn'),
    appsDirPath: document.getElementById('appsDirPath'),
    prereqNodeStatus: document.getElementById('prereqNodeStatus'),
    prereqYtDlpStatus: document.getElementById('prereqYtDlpStatus'),
    progressFooter: document.getElementById('progressFooter'),
    progressText: document.getElementById('progressText'),
    progressPct: document.getElementById('progressPct'),
    progressFill: document.getElementById('progressFill'),
    toast: document.getElementById('toast'),
  };

  let toastTimer = null;
  function showToast(msg, ms = 2800) {
    el.toast.textContent = msg;
    el.toast.hidden = false;
    clearTimeout(toastTimer);
    toastTimer = setTimeout(() => { el.toast.hidden = true; }, ms);
  }

  function applyI18n() {
    document.documentElement.lang = lang;
    for (const node of document.querySelectorAll('[data-i18n]')) {
      const k = node.getAttribute('data-i18n');
      if (k) node.textContent = t(k);
    }
    for (const b of document.querySelectorAll('.lang-btn')) {
      b.classList.toggle('active', b.dataset.lang === lang);
    }
    if (hubState) renderAll();
  }

  function renderWelcome() {
    if (!hubState) return;
    el.welcomeView.hidden = Boolean(hubState.onboardingDone);
    if (hubState.onboardingDone) return;

    el.welcomeAppList.innerHTML = '';
    for (const app of hubState.apps) {
      const meta = I18N[lang].appsDesc[app.id] || { desc: '', icon: 'MS' };
      const row = document.createElement('label');
      row.className = 'welcome-row';

      const left = document.createElement('div');
      left.className = 'welcome-row-left';

      const cb = document.createElement('input');
      cb.type = 'checkbox';
      cb.dataset.welcomeApp = app.id;
      cb.disabled = app.status !== 'available' || app.installed;
      cb.checked = app.status === 'available' && !app.installed;

      const wIco = document.createElement('div');
      wIco.className = 'welcome-app-icon';
      wIco.appendChild(createServiceIconEl(app.id, meta.icon, 'app-icon-img'));

      const info = document.createElement('div');
      const title = document.createElement('div');
      title.style.fontWeight = '700';
      title.style.fontSize = '13.5px';
      title.textContent = app.name;
      const desc = document.createElement('div');
      desc.style.fontSize = '12px';
      desc.style.color = 'var(--text-secondary)';
      desc.textContent = meta.desc;
      info.append(title, desc);
      left.append(cb, wIco, info);

      const pill = document.createElement('span');
      pill.className = 'pill ' + (app.installed ? 'ready' : (app.status === 'available' ? 'update' : 'soon'));
      pill.textContent = app.installed ? t('badgeInstalled') : (app.status === 'available' ? t('badgeAvailable') : t('badgeSoon'));

      row.append(left, pill);
      el.welcomeAppList.appendChild(row);
    }
  }

  function renderHero() {
    if (!hubState) return;
    const app = hubState.apps.find((a) => a.id === selectedAppId) || hubState.apps[0];
    if (!app) return;
    const meta = I18N[lang].appsDesc[app.id] || { desc: '', tags: [] };

    el.heroGlow.style.background = `radial-gradient(circle, ${app.accent}44, transparent 70%)`;
    el.heroTitle.textContent = app.name;
    el.heroDesc.textContent = meta.desc;

    el.heroBadges.innerHTML = '';
    if (app.installed) {
      const b = document.createElement('span');
      b.className = 'pill ready';
      b.textContent = app.externalLink ? t('badgeExternal') : t('badgeInstalled');
      el.heroBadges.appendChild(b);
      if (app.installedVersion) {
        const v = document.createElement('span');
        v.className = 'pill';
        v.textContent = `v${app.installedVersion}`;
        el.heroBadges.appendChild(v);
      }
      if (app.updateAvailable && app.latestVersion) {
        const u = document.createElement('span');
        u.className = 'pill update';
        u.textContent = `${t('badgeUpdate')} (v${app.latestVersion})`;
        el.heroBadges.appendChild(u);
      }
    } else {
      const b = document.createElement('span');
      b.className = 'pill ' + (app.status === 'available' ? 'update' : 'soon');
      b.textContent = app.status === 'available' ? t('badgeAvailable') : t('badgeSoon');
      el.heroBadges.appendChild(b);
    }

    el.heroTags.innerHTML = '';
    for (const tg of (meta.tags || [])) {
      const s = document.createElement('span');
      s.className = 'tag';
      s.textContent = tg;
      el.heroTags.appendChild(s);
    }

    el.heroActions.innerHTML = '';
    if (app.status === 'coming_soon') {
      const btn = document.createElement('button');
      btn.type = 'button';
      btn.className = 'btn btn-secondary';
      btn.disabled = true;
      btn.textContent = t('btnComingSoon');
      el.heroActions.appendChild(btn);
      return;
    }

    if (app.installed) {
      const launchBtn = document.createElement('button');
      launchBtn.type = 'button';
      launchBtn.className = 'btn btn-primary';
      launchBtn.textContent = `▶ ${t('btnLaunch')}`;
      launchBtn.onclick = (e) => handleLaunch(app.id, { forceNew: Boolean(e.ctrlKey) });
      el.heroActions.appendChild(launchBtn);

      if (hubState?.launchInHub !== false) {
        const newTabBtn = document.createElement('button');
        newTabBtn.type = 'button';
        newTabBtn.className = 'btn btn-secondary';
        newTabBtn.textContent = '+ Tab';
        newTabBtn.title = lang === 'ru' ? 'Открыть ещё одну вкладку этого сервиса' : 'Open another tab of this service';
        newTabBtn.onclick = () => handleLaunch(app.id, { forceNew: true });
        el.heroActions.appendChild(newTabBtn);
      }

      const updBtn = document.createElement('button');
      updBtn.type = 'button';
      updBtn.className = app.updateAvailable ? 'btn btn-update-ready' : 'btn btn-secondary';
      updBtn.textContent = app.updateAvailable ? `↑ ${t('btnUpdate')}` : t('btnUpdate');
      updBtn.onclick = () => handleInstallOrUpdate(app.id);
      el.heroActions.appendChild(updBtn);

      const folderBtn = document.createElement('button');
      folderBtn.type = 'button';
      folderBtn.className = 'btn btn-secondary';
      folderBtn.textContent = t('openFolder');
      folderBtn.onclick = () => invoke('open_app_folder', { appId: app.id }).catch((e) => showToast(String(e)));
      el.heroActions.appendChild(folderBtn);

      if (!app.externalLink) {
        const delBtn = document.createElement('button');
        delBtn.type = 'button';
        delBtn.className = 'btn btn-danger';
        delBtn.textContent = t('btnUninstall');
        delBtn.onclick = () => handleUninstall(app.id);
        el.heroActions.appendChild(delBtn);
      }
    } else {
      const instBtn = document.createElement('button');
      instBtn.type = 'button';
      instBtn.className = 'btn btn-primary';
      instBtn.textContent = t('btnInstall');
      instBtn.onclick = () => handleInstallOrUpdate(app.id);
      el.heroActions.appendChild(instBtn);
    }
  }

  function buildAppCard(app) {
    const meta = I18N[lang].appsDesc[app.id] || { desc: '', icon: 'MS' };
    const th = SERVICE_THEMES[app.id] || SERVICE_THEMES['tiktok-scroller'];
    const card = document.createElement('div');
    card.className = 'app-card' + (app.id === selectedAppId ? ' selected' : '');
    card.style.setProperty('--card-accent', th.accent);
    card.style.setProperty('--card-accent2', th.accent2);
    card.style.setProperty('--card-rgb', th.rgb);
    card.onclick = (e) => {
      switchServiceWithWave(app.id, e);
    };

    const top = document.createElement('div');
    top.className = 'app-card-top';
    const ico = document.createElement('div');
    ico.className = 'app-icon-box' + (SERVICE_ICONS[app.id] ? ' has-img' : '');
    ico.appendChild(createServiceIconEl(app.id, meta.icon, 'app-icon-img'));
    const badge = document.createElement('span');
    badge.className = 'pill ' + (app.updateAvailable ? 'update' : (app.installed ? 'ready' : (app.status === 'available' ? 'update' : 'soon')));
    badge.textContent = app.updateAvailable
      ? t('badgeUpdate')
      : (app.installed ? t('badgeInstalled') : (app.status === 'available' ? t('badgeAvailable') : t('badgeSoon')));
    top.append(ico, badge);

    const title = document.createElement('div');
    title.className = 'app-card-title';
    title.textContent = app.name;

    const desc = document.createElement('div');
    desc.className = 'app-card-desc';
    desc.textContent = meta.desc;

    const foot = document.createElement('div');
    foot.className = 'app-card-footer';
    const ver = document.createElement('span');
    ver.textContent = app.installedVersion ? `v${app.installedVersion}` : (app.status === 'available' ? t('notInstalled') : t('badgeSoon'));
    foot.appendChild(ver);

    if (app.installed) {
      const btnWrap = document.createElement('div');
      btnWrap.className = 'card-btn-row';
      const quickBtn = document.createElement('button');
      quickBtn.type = 'button';
      quickBtn.className = app.updateAvailable ? 'btn btn-update-ready btn-sm' : 'btn btn-primary btn-sm';
      quickBtn.textContent = app.updateAvailable ? `↑ ${t('btnUpdate')}` : t('btnLaunch');
      quickBtn.onclick = (e) => {
        e.stopPropagation();
        if (app.updateAvailable) handleInstallOrUpdate(app.id);
        else handleLaunch(app.id, { forceNew: Boolean(e.ctrlKey) });
      };
      btnWrap.appendChild(quickBtn);

      if (!app.updateAvailable && hubState?.launchInHub !== false) {
        const dupCardBtn = document.createElement('button');
        dupCardBtn.type = 'button';
        dupCardBtn.className = 'btn btn-secondary btn-sm btn-plus-tab';
        dupCardBtn.textContent = '+';
        dupCardBtn.title = lang === 'ru' ? 'Открыть в новой вкладке' : 'Open in new tab';
        dupCardBtn.onclick = (e) => {
          e.stopPropagation();
          handleLaunch(app.id, { forceNew: true });
        };
        btnWrap.appendChild(dupCardBtn);
      }
      foot.appendChild(btnWrap);
    }

    card.append(top, title, desc, foot);
    return card;
  }

  function renderGrid() {
    if (!hubState) return;
    const installedList = hubState.apps.filter((a) => a.installed);
    const notInstalledList = hubState.apps.filter((a) => !a.installed);

    if (el.installedGroup && el.installedGrid) {
      el.installedGroup.hidden = installedList.length === 0;
      if (el.installedCountMeta) el.installedCountMeta.textContent = String(installedList.length);
      el.installedGrid.innerHTML = '';
      for (const app of installedList) el.installedGrid.appendChild(buildAppCard(app));
    }

    if (el.appsDivider) {
      el.appsDivider.hidden = installedList.length === 0 || notInstalledList.length === 0;
    }

    if (el.notInstalledGroup && el.notInstalledGrid) {
      el.notInstalledGroup.hidden = notInstalledList.length === 0;
      if (el.notInstalledCountMeta) el.notInstalledCountMeta.textContent = String(notInstalledList.length);
      el.notInstalledGrid.innerHTML = '';
      for (const app of notInstalledList) el.notInstalledGrid.appendChild(buildAppCard(app));
    }

    const anyUpdate = Boolean(hubState.hubUpdateAvailable) || hubState.apps.some((a) => a.updateAvailable);
    if (el.checkUpdatesBtn) {
      el.checkUpdatesBtn.classList.toggle('btn-update-ready', anyUpdate);
      el.checkUpdatesBtn.classList.toggle('btn-secondary', !anyUpdate);
    }
    if (el.hubSelfUpdateBtn) {
      el.hubSelfUpdateBtn.hidden = !hubState.hubUpdateAvailable;
    }
    if (el.settingsUpdateHubBtn) {
      el.settingsUpdateHubBtn.classList.toggle('btn-update-ready', Boolean(hubState.hubUpdateAvailable));
      el.settingsUpdateHubBtn.classList.toggle('btn-secondary', !hubState.hubUpdateAvailable);
    }
    if (el.hubUpdateStatusText) {
      el.hubUpdateStatusText.textContent = hubState.hubUpdateAvailable
        ? `${t('hubUpdateAvail')} (v${hubState.hubVersion})`
        : `v${hubState.hubVersion} - ${t('hubUpToDate')}`;
    }
  }

  function renderSettings() {
    if (!hubState) return;
    el.hubVersionBadge.textContent = `v${hubState.hubVersion}`;
    if (el.launchInHubToggle) el.launchInHubToggle.checked = hubState.launchInHub !== false;
    if (el.autoLaunchSelect) {
      el.autoLaunchSelect.innerHTML = '';
      const noneOpt = document.createElement('option');
      noneOpt.value = '';
      noneOpt.textContent = t('autoLaunchNone');
      el.autoLaunchSelect.appendChild(noneOpt);
      for (const app of (hubState.apps || [])) {
        const opt = document.createElement('option');
        opt.value = app.id;
        if (app.installed) {
          opt.textContent = app.name;
        } else if (app.status === 'coming_soon') {
          opt.textContent = `${app.name} (${t('badgeSoon')})`;
          opt.disabled = true;
        } else {
          opt.textContent = `${app.name} (${t('notInstalled')})`;
          opt.disabled = true;
        }
        el.autoLaunchSelect.appendChild(opt);
      }
      el.autoLaunchSelect.value = hubState.autoLaunchApp || '';
    }
    el.appsDirPath.textContent = hubState.appsDir;
    el.prereqNodeStatus.textContent = hubState.prereqs?.nodeVersion
      ? `${t('foundInstalled')}: ${hubState.prereqs.nodeVersion}`
      : t('notInstalled');
    el.prereqYtDlpStatus.textContent = hubState.prereqs?.ytdlpVersion
      ? `${t('foundInstalled')}: ${hubState.prereqs.ytdlpVersion}`
      : t('notInstalled');
  }

  function renderAll() {
    renderWelcome();
    renderHero();
    renderGrid();
    renderSettings();
  }

  function renderTabStrip() {
    if (el.hubHomeTab) {
      el.hubHomeTab.classList.toggle('active', activeTabId === 'hub');
      el.hubHomeTab.setAttribute('aria-selected', activeTabId === 'hub' ? 'true' : 'false');
    }
    if (!el.openTabsList) return;
    el.openTabsList.innerHTML = '';
    for (const tab of openTabs) {
      const th = SERVICE_THEMES[tab.appId] || SERVICE_THEMES['tiktok-scroller'];
      const btn = document.createElement('div');
      btn.className = 'browser-tab' + (tab.id === activeTabId ? ' active' : '');
      btn.role = 'tab';
      btn.tabIndex = 0;
      btn.dataset.tabId = tab.id;
      btn.style.setProperty('--tab-accent', th.accent);
      btn.style.setProperty('--tab-rgb', th.rgb);
      btn.setAttribute('aria-selected', tab.id === activeTabId ? 'true' : 'false');

      const icoEl = SERVICE_ICONS[tab.appId]
        ? createServiceIconEl(tab.appId, '', 'tab-icon-img')
        : (() => { const d = document.createElement('span'); d.className = 'tab-dot'; return d; })();

      const title = document.createElement('span');
      title.className = 'tab-title';
      title.textContent = tab.title;

      const dupBtn = document.createElement('button');
      dupBtn.type = 'button';
      dupBtn.className = 'tab-dup-btn';
      dupBtn.textContent = '+';
      dupBtn.title = lang === 'ru' ? 'Открыть ещё одну вкладку этого сервиса' : 'Open another tab of this service';
      dupBtn.onclick = (e) => {
        e.stopPropagation();
        handleLaunch(tab.appId, { forceNew: true });
      };

      const closeBtn = document.createElement('button');
      closeBtn.type = 'button';
      closeBtn.className = 'tab-close-btn';
      closeBtn.textContent = '✕';
      closeBtn.title = 'Close tab (Ctrl+W)';
      closeBtn.onclick = (e) => {
        e.stopPropagation();
        closeTab(tab.id);
      };

      btn.onclick = () => activateTab(tab.id);
      btn.onauxclick = (e) => {
        if (e.button === 1) {
          e.preventDefault();
          closeTab(tab.id);
        }
      };

      btn.append(icoEl, title, dupBtn, closeBtn);
      el.openTabsList.appendChild(btn);
    }
  }

  function activateTab(tabId) {
    const prevTab = openTabs.find((t) => t.id === activeTabId);
    const nextTab = openTabs.find((t) => t.id === tabId);
    const targetId = nextTab ? nextTab.id : 'hub';

    if (prevTab && prevTab.id !== targetId) {
      if (prevTab.appId === 'tiktok-scroller') {
        invoke('tiktok_stage_hide').catch(() => {});
      }
      if (prevTab.appId === 'youtube-pip') {
        invoke('youtube_stage_hide').catch(() => {});
      }
    }

    activeTabId = targetId;

    if (el.tabsViewport) {
      el.tabsViewport.hidden = activeTabId === 'hub';
    }
    for (const tab of openTabs) {
      tab.iframe.hidden = tab.id !== activeTabId;
    }

    if (nextTab) {
      applyThemeVars(nextTab.appId);
      if (nextTab.appId === 'tiktok-scroller' || nextTab.appId === 'youtube-pip') {
        try {
          nextTab.iframe.contentWindow?.postMessage({ type: 'ms-tab-activated' }, '*');
        } catch {}
      }
    } else {
      invoke('tiktok_stage_hide').catch(() => {});
      invoke('youtube_stage_hide').catch(() => {});
      applyThemeVars(selectedAppId);
    }

    renderTabStrip();
  }

  function openOrFocusTab({ appId, title, url, forceNew = false }) {
    if (!forceNew) {
      const existing = openTabs.find((t) => t.appId === appId);
      if (existing) {
        activateTab(existing.id);
        return;
      }
    }
    tabSeq += 1;
    const sameAppCount = openTabs.filter((t) => t.appId === appId).length;
    const displayTitle = sameAppCount > 0 ? `${title} #${sameAppCount + 1}` : title;
    const id = `tab_${tabSeq}`;
    const iframe = document.createElement('iframe');
    iframe.className = 'app-tab-frame';
    iframe.allow = 'autoplay; fullscreen; clipboard-read; clipboard-write';
    iframe.src = url;
    iframe.hidden = true;
    el.tabsViewport?.appendChild(iframe);

    openTabs.push({ id, appId, title: displayTitle, url, iframe });
    activateTab(id);
  }

  function closeTab(tabId) {
    const idx = openTabs.findIndex((t) => t.id === tabId);
    if (idx === -1) return;
    const [tab] = openTabs.splice(idx, 1);
    const hasMoreOfSame = openTabs.some((t) => t.appId === tab.appId);
    if (tab.appId === 'tiktok-scroller') {
      invoke(hasMoreOfSame ? 'tiktok_stage_hide' : 'tiktok_stage_unload').catch(() => {});
    } else if (tab.appId === 'youtube-pip') {
      invoke(hasMoreOfSame ? 'youtube_stage_hide' : 'youtube_stage_unload').catch(() => {});
    }
    try {
      tab.iframe.src = 'about:blank';
      tab.iframe.remove();
    } catch {}

    if (activeTabId === tabId) {
      const fallback = openTabs[idx] || openTabs[idx - 1];
      activateTab(fallback ? fallback.id : 'hub');
    } else {
      renderTabStrip();
    }
  }

  async function handleLaunch(appId, { forceNew = false } = {}) {
    try {
      const res = await invoke('launch_app', { appId });
      if (res && res.embedded && res.url && el.tabsViewport) {
        const appObj = hubState?.apps?.find((a) => a.id === appId);
        const hubUrl = res.url.includes('?') ? `${res.url}&hub=1` : `${res.url}/?hub=1`;
        openOrFocusTab({
          appId,
          title: appObj?.name || appId,
          url: hubUrl,
          forceNew,
        });
        return;
      }
      showToast(res?.message || String(res), 2200);
    } catch (err) {
      showToast(String(err), 4000);
    }
  }

  el.hubHomeTab?.addEventListener('click', () => activateTab('hub'));
  el.newTabBtn?.addEventListener('click', () => {
    activateTab('hub');
    activeView = 'home';
    for (const n of document.querySelectorAll('.nav-item')) {
      n.classList.toggle('active', n.dataset.view === 'home');
    }
    el.libraryView.hidden = false;
    el.settingsView.hidden = true;
  });

  // Browser tab shortcuts: Ctrl+W closes active service tab, Ctrl+1..9 switches tabs
  window.addEventListener('keydown', (e) => {
    if (!e.ctrlKey || e.altKey) return;
    if ((e.key === 'w' || e.key === 'W' || e.key === 'ц' || e.key === 'Ц') && activeTabId !== 'hub') {
      e.preventDefault();
      closeTab(activeTabId);
      return;
    }
    if (e.key >= '1' && e.key <= '9') {
      const n = Number(e.key);
      if (n === 1) {
        e.preventDefault();
        activateTab('hub');
      } else if (openTabs[n - 2]) {
        e.preventDefault();
        activateTab(openTabs[n - 2].id);
      }
    }
  });

  // Bridge postMessage commands from embedded service iframes to native child webviews (tiktok_stage / youtube_stage)
  window.addEventListener('message', (ev) => {
    const d = ev.data;
    if (!d || typeof d.cmd !== 'string') return;
    const activeTab = openTabs.find((t) => t.id === activeTabId);
    const cmd = d.cmd;
    const numParam = (val, fallback) => {
      if (val === null || val === '') return fallback;
      const n = Number(val);
      return Number.isFinite(n) ? n : fallback;
    };
    if (d.type === 'tt-hub-ctrl') {
      if (cmd.startsWith('tiktok-show')) {
        if (!activeTab || activeTab.appId !== 'tiktok-scroller') return;
        const q = new URLSearchParams(cmd.split('?')[1] || '');
        invoke('tiktok_stage_show', {
          x: numParam(q.get('x'), 340),
          y: numParam(q.get('y'), 90),
          w: numParam(q.get('w'), 700),
          h: numParam(q.get('h'), 580),
        }).catch(() => {});
      } else if (cmd.startsWith('tiktok-hide')) {
        invoke('tiktok_stage_hide').catch(() => {});
      } else if (cmd.startsWith('tiktok-pip')) {
        invoke('tiktok_stage_pip').catch(() => {});
      }
    } else if (d.type === 'yt-hub-ctrl') {
      if (cmd.startsWith('youtube-show')) {
        if (!activeTab || activeTab.appId !== 'youtube-pip') return;
        const q = new URLSearchParams(cmd.split('?')[1] || '');
        invoke('youtube_stage_show', {
          x: numParam(q.get('x'), 320),
          y: numParam(q.get('y'), 50),
          w: numParam(q.get('w'), 840),
          h: numParam(q.get('h'), 640),
        }).catch(() => {});
      } else if (cmd.startsWith('youtube-hide')) {
        invoke('youtube_stage_hide').catch(() => {});
      } else if (cmd.startsWith('youtube-fullscreen')) {
        const on = cmd.includes('on=1');
        invoke('youtube_stage_fullscreen', { enabled: on })
          .then(() => {
            if (!on && activeTab && activeTab.appId === 'youtube-pip') {
              setTimeout(() => {
                try { activeTab.iframe.contentWindow?.postMessage({ type: 'ms-tab-activated' }, '*'); } catch {}
              }, 120);
            }
          })
          .catch(() => {});
      } else if (cmd === 'youtube-focus') {
        invoke('youtube_stage_focus').catch(() => {});
      }
    }
  });

  el.launchInHubToggle?.addEventListener('change', async () => {
    try {
      hubState = await invoke('set_launch_in_hub', { enabled: el.launchInHubToggle.checked });
      renderSettings();
    } catch (err) {
      showToast(String(err), 3500);
    }
  });

  el.autoLaunchSelect?.addEventListener('change', async () => {
    try {
      const val = el.autoLaunchSelect.value || null;
      hubState = await invoke('set_auto_launch_app', { appId: val });
      renderSettings();
    } catch (err) {
      showToast(String(err), 3500);
    }
  });

  async function handleInstallOrUpdate(appId) {
    el.progressFooter.hidden = false;
    el.progressText.textContent = 'Starting...';
    el.progressPct.textContent = '5%';
    el.progressFill.style.width = '5%';
    try {
      hubState = await invoke('install_or_update_app', { appId });
      for (const tab of openTabs) {
        if (tab.appId === appId) {
          tab.iframe.src = tab.url;
        }
      }
      renderAll();
      showToast('Installed / Updated successfully!', 3000);
    } catch (err) {
      showToast(String(err), 4500);
    } finally {
      setTimeout(() => { el.progressFooter.hidden = true; }, 700);
    }
  }

  async function handleUninstall(appId) {
    try {
      hubState = await invoke('uninstall_app', { appId });
      renderAll();
      showToast('Removed.', 2500);
    } catch (err) {
      showToast(String(err), 4500);
    }
  }

  // Titlebar drag & controls
  for (const d of [document.getElementById('tbDragLeft'), document.getElementById('tbDragSpacer')]) {
    d?.addEventListener('mousedown', (e) => { if (e.button === 0 && !e.target.closest('button')) invoke('win_drag').catch(() => {}); });
    d?.addEventListener('dblclick', (e) => { if (!e.target.closest('button')) invoke('win_toggle_maximize').catch(() => {}); });
  }
  document.getElementById('winMinBtn')?.addEventListener('click', () => invoke('win_minimize').catch(() => {}));
  document.getElementById('winMaxBtn')?.addEventListener('click', () => invoke('win_toggle_maximize').catch(() => {}));
  document.getElementById('winCloseBtn')?.addEventListener('click', () => invoke('win_close').catch(() => {}));

  // Language switcher
  for (const b of document.querySelectorAll('.lang-btn')) {
    b.addEventListener('click', () => {
      lang = b.dataset.lang === 'ru' ? 'ru' : 'en';
      localStorage.setItem('ms_lang', lang);
      applyI18n();
    });
  }

  // Sidebar navigation
  for (const navBtn of document.querySelectorAll('.nav-item')) {
    navBtn.addEventListener('click', () => {
      activeView = navBtn.dataset.view || 'home';
      for (const n of document.querySelectorAll('.nav-item')) {
        n.classList.toggle('active', n.dataset.view === activeView);
      }
      el.libraryView.hidden = activeView === 'settings';
      el.settingsView.hidden = activeView !== 'settings';
      renderGrid();
    });
  }

  // Welcome buttons
  el.welcomeSkipBtn?.addEventListener('click', async () => {
    hubState = await invoke('set_onboarding_done', { done: true });
    renderAll();
  });

  el.welcomeInstallBtn?.addEventListener('click', async () => {
    const checked = Array.from(el.welcomeAppList.querySelectorAll('input[type="checkbox"]:checked'))
      .map((cb) => cb.dataset.welcomeApp)
      .filter(Boolean);
    hubState = await invoke('set_onboarding_done', { done: true });
    renderAll();
    for (const id of checked) {
      await handleInstallOrUpdate(id);
    }
  });

  async function handleSelfUpdateHub() {
    el.progressFooter.hidden = false;
    el.progressText.textContent = 'Updating MediaSource...';
    el.progressPct.textContent = '10%';
    el.progressFill.style.width = '10%';
    try {
      await invoke('self_update_hub');
    } catch (err) {
      showToast(String(err), 4500);
      el.progressFooter.hidden = true;
    }
  }

  el.hubSelfUpdateBtn?.addEventListener('click', handleSelfUpdateHub);
  el.settingsUpdateHubBtn?.addEventListener('click', handleSelfUpdateHub);

  // Settings & Updates
  document.getElementById('checkUpdatesBtn')?.addEventListener('click', async (e) => {
    const btn = e.currentTarget;
    btn.disabled = true;
    btn.textContent = t('checking');
    try {
      hubState = await invoke('check_all_updates');
      renderAll();
      const updCount =
        (hubState?.hubUpdateAvailable ? 1 : 0) +
        (hubState?.apps || []).filter((a) => a.updateAvailable).length;
      showToast(
        updCount > 0 ? t('updatesFoundCount').replace('{n}', String(updCount)) : t('updatesChecked'),
        3200
      );
    } catch (err) {
      showToast(String(err), 4000);
    } finally {
      btn.disabled = false;
      btn.textContent = t('checkUpdates');
    }
  });

  document.getElementById('openAppsDirBtn')?.addEventListener('click', () => {
    invoke('open_app_folder', { appId: '' }).catch((e) => showToast(String(e)));
  });

  document.getElementById('installNodeBtn')?.addEventListener('click', async (e) => {
    e.currentTarget.disabled = true;
    showToast('Installing Node.js via winget...', 3000);
    try {
      hubState = await invoke('install_prerequisite', { tool: 'nodejs' });
      renderSettings();
    } finally {
      e.currentTarget.disabled = false;
    }
  });

  document.getElementById('installYtDlpBtn')?.addEventListener('click', async (e) => {
    e.currentTarget.disabled = true;
    showToast('Installing yt-dlp via winget...', 3000);
    try {
      hubState = await invoke('install_prerequisite', { tool: 'ytdlp' });
      renderSettings();
    } finally {
      e.currentTarget.disabled = false;
    }
  });

  document.getElementById('reopenWelcomeBtn')?.addEventListener('click', async () => {
    hubState = await invoke('set_onboarding_done', { done: false });
    renderAll();
  });

  // Listen to Rust progress events
  if (window.__TAURI__?.event?.listen) {
    window.__TAURI__.event.listen('hub-progress', (ev) => {
      const p = ev.payload || {};
      el.progressFooter.hidden = false;
      if (p.message) el.progressText.textContent = p.message;
      if (typeof p.percent === 'number') {
        el.progressPct.textContent = `${p.percent}%`;
        el.progressFill.style.width = `${p.percent}%`;
      }
    });
  }

  // Initial load + automatic silent update check so Update button lights up green when an update exists
  applyThemeVars(selectedAppId);
  applyI18n();
  invoke('get_hub_state')
    .then((st) => {
      hubState = st;
      if (hubState.autoLaunchApp) {
        const autoApp = (hubState.apps || []).find((a) => a.id === hubState.autoLaunchApp && a.installed);
        if (autoApp) {
          selectedAppId = autoApp.id;
          applyThemeVars(selectedAppId);
        }
      }
      renderAll();
      if (hubState.onboardingDone && hubState.autoLaunchApp) {
        const autoApp = (hubState.apps || []).find((a) => a.id === hubState.autoLaunchApp && a.installed);
        if (autoApp) {
          handleLaunch(autoApp.id);
        }
      }
      invoke('check_all_updates')
        .then((fresh) => {
          hubState = fresh;
          renderAll();
        })
        .catch(() => {});
    })
    .catch(() => {
      // Preview fallback outside Tauri
      hubState = {
        hubVersion: '1.0.0',
        appsDir: 'apps/',
        onboardingDone: false,
        prereqs: { nodeVersion: null, ytdlpVersion: null },
        apps: [
          { id: 'tiktok-scroller', name: 'TikTok Scroller', status: 'available', accent: '#fe2c55', installed: false },
          { id: 'youtube-pip', name: 'YouTube PiP & Feed', status: 'coming_soon', accent: '#ff3b30', installed: false },
          { id: 'watch-together', name: 'Watch Together', status: 'coming_soon', accent: '#7c5cff', installed: false },
          { id: 'listen-together', name: 'Listen Together', status: 'coming_soon', accent: '#25f4ee', installed: false },
        ],
      };
      renderAll();
    });
})();
