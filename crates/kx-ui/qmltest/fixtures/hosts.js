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
      "shortcut.file-explorer": "مدير الملفات",
      "shortcut.lock-pc": "قفل الشاشة",
      "shortcut.task-manager": "مراقب النظام",
      "snip.dim-no-video": "لا يستطيع هذا الحاسوب تسجيل الفيديو."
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
      "shortcut.file-explorer": "فايندر",
      "shortcut.lock-pc": "قفل الشاشة",
      "shortcut.task-manager": "مراقب النشاط",
      "snip.dim-no-video": "لا يستطيع هذا الحاسوب تسجيل الفيديو."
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
      "shortcut.file-explorer": "مستكشف الملفات",
      "shortcut.lock-pc": "تأمين الكمبيوتر",
      "shortcut.task-manager": "إدارة المهام",
      "snip.dim-no-video": "لا يستطيع هذا الحاسوب تسجيل الفيديو. في إصدار Windows N، أضف حزمة Media Feature Pack."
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
      "shortcut.file-explorer": "File Explorer",
      "shortcut.lock-pc": "Lock PC",
      "shortcut.task-manager": "Task Manager",
      "snip.dim-no-video": "This PC can't record video. On Windows N, add the Media Feature Pack."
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
      "shortcut.file-explorer": "Explorateur de fichiers",
      "shortcut.lock-pc": "Verrouiller le PC",
      "shortcut.task-manager": "Gestionnaire des tâches",
      "snip.dim-no-video": "Ce PC ne peut pas enregistrer de vidéo. Sous Windows N, ajoutez le Media Feature Pack."
    }
  }
};
