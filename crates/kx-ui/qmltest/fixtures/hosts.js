.pragma library
// Written by kx-ui's texts test; do not edit.
var system = "win";
var icons = {
  "linux": "system_key.linux",
  "macos": "system_key.macos",
  "windows": "system_key.windows"
};
var texts = {
  "ar": {
    "linux": {
      "key.alt": "مفتاح Alt",
      "key.ctrl": "مفتاح Ctrl",
      "key.win": "مفتاح Super",
      "label.alt": "Alt",
      "label.altgr": "AltGr",
      "label.ctrl": "Ctrl",
      "label.esc": "Esc",
      "label.win": "Super",
      "set-note.sign-in-off": "أُوقف من تطبيقات بدء التشغيل في سطح المكتب. شغّله مجددًا من هناك.",
      "shortcut.file-explorer": "مدير الملفات",
      "shortcut.lock-pc": "قفل الشاشة",
      "shortcut.task-manager": "مراقب النظام",
      "snip.dim-no-video": "لا يستطيع هذا الكمبيوتر تسجيل الفيديو."
    },
    "macos": {
      "key.alt": "مفتاح Option",
      "key.ctrl": "مفتاح Control",
      "key.win": "مفتاح Command",
      "label.alt": "option",
      "label.altgr": "AltGr",
      "label.ctrl": "control",
      "label.esc": "esc",
      "label.win": "cmd",
      "set-note.sign-in-off": "أُوقف من النظام. لتشغيله: إعدادات النظام، ثم عام، ثم عناصر تسجيل الدخول.",
      "shortcut.file-explorer": "فايندر",
      "shortcut.lock-pc": "قفل الشاشة",
      "shortcut.task-manager": "مراقب النشاط",
      "snip.dim-no-video": "لا يستطيع هذا الكمبيوتر تسجيل الفيديو."
    },
    "windows": {
      "key.alt": "مفتاح Alt",
      "key.ctrl": "مفتاح Ctrl",
      "key.win": "مفتاح Windows",
      "label.alt": "Alt",
      "label.altgr": "AltGr",
      "label.ctrl": "Ctrl",
      "label.esc": "Esc",
      "label.win": "Win",
      "notice.hidden-run": "شُغِّل KeyXtend من داخل {$app}، حيث يُخفي Windows ما يحفظه KeyXtend، لذا لن يُحفَظ أي شيء هذه المرة. أنهِ KeyXtend، ثم شغّله من قائمة ابدأ.",
      "notice.simple-installed": "يعمل KeyXtend بالطريقة البسيطة، فيبقى تحت قائمة ابدأ ولا يستطيع الكتابة في التطبيقات التي تعمل كمسؤول. لتغيير ذلك، شغّل برنامج التثبيت مرة أخرى واختر «نعم، صلاحيات كاملة».",
      "notice.simple-portable": "تبقى نسخة KeyXtend المحمولة تحت قائمة ابدأ ولا تستطيع الكتابة في التطبيقات التي تعمل كمسؤول. لتغيير ذلك، ثبّت KeyXtend واختر «نعم، صلاحيات كاملة».",
      "set-note.sign-in-off": "أُوقف من النظام. لتشغيله: الإعدادات، ثم التطبيقات، ثم بدء التشغيل.",
      "shortcut.file-explorer": "مستكشف الملفات",
      "shortcut.lock-pc": "تأمين الكمبيوتر",
      "shortcut.task-manager": "إدارة المهام",
      "snip.dim-no-video": "لا يستطيع هذا الكمبيوتر تسجيل الفيديو. في إصدار Windows N، أضف حزمة Media Feature Pack.",
      "start.failed": "تعذّر بدء تشغيل KeyXtend. للكتابة الآن، شغّل لوحة المفاتيح على الشاشة في Windows: الإعدادات، ثم إمكانية الوصول (أو «سهولة الوصول» في Windows 10)، ثم لوحة المفاتيح."
    }
  },
  "en": {
    "linux": {
      "key.alt": "Alt",
      "key.ctrl": "Ctrl",
      "key.win": "Super key",
      "label.alt": "Alt",
      "label.altgr": "AltGr",
      "label.ctrl": "Ctrl",
      "label.esc": "Esc",
      "label.win": "Super",
      "set-note.sign-in-off": "Turned off in the desktop's startup apps. Turn it on again there.",
      "shortcut.file-explorer": "File manager",
      "shortcut.lock-pc": "Lock screen",
      "shortcut.task-manager": "System monitor",
      "snip.dim-no-video": "This computer can't record video."
    },
    "macos": {
      "key.alt": "Option",
      "key.ctrl": "Control",
      "key.win": "Command",
      "label.alt": "option",
      "label.altgr": "AltGr",
      "label.ctrl": "control",
      "label.esc": "esc",
      "label.win": "cmd",
      "set-note.sign-in-off": "Turned off in the system. To turn it on: System Settings, General, Login Items.",
      "shortcut.file-explorer": "Finder",
      "shortcut.lock-pc": "Lock screen",
      "shortcut.task-manager": "Activity Monitor",
      "snip.dim-no-video": "This computer can't record video."
    },
    "windows": {
      "key.alt": "Alt",
      "key.ctrl": "Ctrl",
      "key.win": "Windows key",
      "label.alt": "Alt",
      "label.altgr": "AltGr",
      "label.ctrl": "Ctrl",
      "label.esc": "Esc",
      "label.win": "Win",
      "notice.hidden-run": "KeyXtend was started from inside {$app}, where Windows hides what KeyXtend saves, so nothing is saved this time. Quit KeyXtend, then start it from the Start menu.",
      "notice.simple-installed": "KeyXtend runs the simple way, so it stays below the Start menu and cannot type into apps run as administrator. To change this, run the installer again and choose \"Yes, full powers\".",
      "notice.simple-portable": "The portable KeyXtend stays below the Start menu and cannot type into apps run as administrator. To change this, install KeyXtend and choose \"Yes, full powers\".",
      "set-note.sign-in-off": "Turned off in the system. To turn it on: Settings, Apps, Startup.",
      "shortcut.file-explorer": "File Explorer",
      "shortcut.lock-pc": "Lock PC",
      "shortcut.task-manager": "Task Manager",
      "snip.dim-no-video": "This PC can't record video. On Windows N, add the Media Feature Pack.",
      "start.failed": "KeyXtend could not start. To type now, turn on the On-Screen Keyboard of Windows: Settings, Accessibility (Ease of Access on Windows 10), Keyboard."
    }
  },
  "fr": {
    "linux": {
      "key.alt": "Alt",
      "key.ctrl": "Ctrl",
      "key.win": "Touche Super",
      "label.alt": "Alt",
      "label.altgr": "Alt Gr",
      "label.ctrl": "Ctrl",
      "label.esc": "Échap",
      "label.win": "Super",
      "set-note.sign-in-off": "Désactivé dans les applications au démarrage du bureau. Réactivez-le là-bas.",
      "shortcut.file-explorer": "Gestionnaire de fichiers",
      "shortcut.lock-pc": "Verrouiller l’écran",
      "shortcut.task-manager": "Moniteur système",
      "snip.dim-no-video": "Cet ordinateur ne peut pas enregistrer de vidéo."
    },
    "macos": {
      "key.alt": "Option",
      "key.ctrl": "Contrôle",
      "key.win": "Commande",
      "label.alt": "alt",
      "label.altgr": "AltGr",
      "label.ctrl": "ctrl",
      "label.esc": "esc",
      "label.win": "cmd",
      "set-note.sign-in-off": "Désactivé dans le système. Pour l’activer : Réglages Système, Général, Ouverture.",
      "shortcut.file-explorer": "Finder",
      "shortcut.lock-pc": "Verrouiller l’écran",
      "shortcut.task-manager": "Moniteur d’activité",
      "snip.dim-no-video": "Cet ordinateur ne peut pas enregistrer de vidéo."
    },
    "windows": {
      "key.alt": "Alt",
      "key.ctrl": "Ctrl",
      "key.win": "Touche Windows",
      "label.alt": "Alt",
      "label.altgr": "Alt Gr",
      "label.ctrl": "Ctrl",
      "label.esc": "Échap",
      "label.win": "Win",
      "notice.hidden-run": "KeyXtend a été lancé depuis {$app}, où Windows cache ce que KeyXtend enregistre : rien n’est donc enregistré cette fois. Quittez KeyXtend, puis relancez-le depuis le menu Démarrer.",
      "notice.simple-installed": "KeyXtend fonctionne de la manière simple : il reste sous le menu Démarrer et ne peut rien saisir dans les applications lancées en tant qu’administrateur. Pour changer cela, relancez l’installation et choisissez « Oui, les pleins pouvoirs ».",
      "notice.simple-portable": "La version portable de KeyXtend reste sous le menu Démarrer et ne peut rien saisir dans les applications lancées en tant qu’administrateur. Pour changer cela, installez KeyXtend et choisissez « Oui, les pleins pouvoirs ».",
      "set-note.sign-in-off": "Désactivé dans le système. Pour l’activer : Paramètres, Applications, Démarrage.",
      "shortcut.file-explorer": "Explorateur de fichiers",
      "shortcut.lock-pc": "Verrouiller le PC",
      "shortcut.task-manager": "Gestionnaire des tâches",
      "snip.dim-no-video": "Ce PC ne peut pas enregistrer de vidéo. Sous Windows N, ajoutez le Media Feature Pack.",
      "start.failed": "KeyXtend n’a pas pu démarrer. Pour écrire maintenant, activez le Clavier visuel de Windows : Paramètres, Accessibilité (Options d’ergonomie sous Windows 10), Clavier."
    }
  }
};
