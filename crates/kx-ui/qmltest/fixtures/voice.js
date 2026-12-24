.pragma library
// Written by kx-ui's texts test; do not edit.
var acts = {
  "bar": "bar",
  "button": "button",
  "caret": "caret",
  "chip": "chip",
  "cloud": "cloud",
  "compare": "compare",
  "confirm": "confirm",
  "fetch": "fetch",
  "flip": "flip",
  "gear": "gear",
  "keep": "keep",
  "local": "local",
  "minus": "minus",
  "open": "open",
  "over": "over",
  "page": "page",
  "paste": "paste",
  "pick": "pick",
  "plus": "plus",
  "row": "row",
  "save": "save",
  "service": "service",
  "step": "step",
  "text": "text",
  "wheel": "wheel"
};
var views = {
  "ar": {
    "cancelled": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "anyway",
            "kind": "bar",
            "label": "تحويل التسجيل إلى نص",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cancelled",
          "text": "أُلغي الإملاء، ولم يُكتب شيء."
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 14,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "checking": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "checking",
          "text": "ما زال الملف المختار قيد الفحص. حاول مرة أخرى بعد قليل."
        },
        "mic": true,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 16,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloud-assemblyai": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "جارٍ الاستماع…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "AssemblyAI",
        "said": "يُرسَل صوتك إلى AssemblyAI عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 44,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloud-custom": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "جارٍ الاستماع…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "مخصّص",
        "said": "يُرسَل صوتك إلى العنوان الذي تكتبه عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 36,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloud-elevenlabs": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "جارٍ الاستماع…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "ElevenLabs",
        "said": "يُرسَل صوتك إلى ElevenLabs عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 40,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloud-gemini": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "جارٍ الاستماع…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Gemini",
        "said": "يُرسَل صوتك إلى Gemini عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 42,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloud-groq": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "جارٍ الاستماع…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "يُرسَل صوتك إلى Groq عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 34,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloud-openrouter": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "جارٍ الاستماع…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "OpenRouter",
        "said": "يُرسَل صوتك إلى OpenRouter عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 38,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudAccount": {
      "bar": {
        "acts": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "إعادة المحاولة",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "استخدام النموذج المحلي",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "service",
            "kind": "bar",
            "label": "فتح الخدمة",
            "on": true,
            "tone": "plain"
          }
        ],
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "تطلب الخدمة خطوةً على موقعها، مثل التحقق أو وسيلة دفع أو حدٍّ للإنفاق."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "يُرسَل صوتك إلى Groq عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 28,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudKey": {
      "bar": {
        "acts": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "إعادة المحاولة",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "استخدام النموذج المحلي",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "icon": "service_key",
            "id": "service",
            "kind": "bar",
            "label": "فتح الخدمة",
            "on": true,
            "tone": "plain"
          }
        ],
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "رفضت الخدمة المفتاح. تحقّق منه في صفحة المفتاح."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "يُرسَل صوتك إلى Groq عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 24,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudListening": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "جارٍ الاستماع…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "يُرسَل صوتك إلى Groq عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 19,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudNet": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "إعادة المحاولة",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "استخدام النموذج المحلي",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "تنزيل · 776 ميغابايت",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "لم تستجب الخدمة. تحقّق من الشبكة وحاول مرة أخرى."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "يُرسَل صوتك إلى Groq عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 25,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudNoLocal": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "استخدام النموذج المحلي",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "لا يُرسَل ما يُملى في حقل كلمة المرور هذا إلى السحابة، ولا يوجد نموذج محلي جاهز."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "يُرسَل صوتك إلى Groq عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 29,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudNothing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": "لم يُسمع شيء بعد",
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "لم يُسمع شيء بعد",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "يُرسَل صوتك إلى Groq عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 20,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudOff": {
      "bar": {
        "acts": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "إعادة المحاولة",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "استخدام النموذج المحلي",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "تنزيل · 776 ميغابايت",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "service",
            "kind": "bar",
            "label": "فتح الخدمة",
            "on": true,
            "tone": "plain"
          }
        ],
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "الخدمة معطّلة، فلم يُرسَل شيء."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "يُرسَل صوتك إلى Groq عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 26,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudTranscribing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "جارٍ تحويل الكلام إلى نص…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "يُرسَل صوتك إلى Groq عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 21,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudTranscribing-assemblyai": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "جارٍ تحويل الكلام إلى نص…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "AssemblyAI",
        "said": "يُرسَل صوتك إلى AssemblyAI عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 45,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudTranscribing-custom": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "جارٍ تحويل الكلام إلى نص…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "مخصّص",
        "said": "يُرسَل صوتك إلى العنوان الذي تكتبه عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 37,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudTranscribing-elevenlabs": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "جارٍ تحويل الكلام إلى نص…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "ElevenLabs",
        "said": "يُرسَل صوتك إلى ElevenLabs عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 41,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudTranscribing-gemini": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "جارٍ تحويل الكلام إلى نص…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Gemini",
        "said": "يُرسَل صوتك إلى Gemini عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 43,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudTranscribing-groq": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "جارٍ تحويل الكلام إلى نص…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "يُرسَل صوتك إلى Groq عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 35,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudTranscribing-openrouter": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "جارٍ تحويل الكلام إلى نص…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "OpenRouter",
        "said": "يُرسَل صوتك إلى OpenRouter عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 39,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudUnseen": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "إعادة المحاولة",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "استخدام النموذج المحلي",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "تنزيل · 776 ميغابايت",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "لم يحدّد النظام أي حقل هو النشط، فلم يُرسَل شيء. حاول مرة أخرى."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "يُرسَل صوتك إلى Groq عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 27,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudWarned": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "جارٍ الاستماع…، تستخدم الخدمة صوتك لتدريب نماذجها افتراضيًا. لإيقاف ذلك، عطِّل هذا الخيار في قائمة ملفك الشخصي: Terms and privacy → Data use → Improve the models for everyone",
        "state": "listening",
        "warn": "تستخدم الخدمة صوتك لتدريب نماذجها افتراضيًا. لإيقاف ذلك، عطِّل هذا الخيار في قائمة ملفك الشخصي: Terms and privacy → Data use → Improve the models for everyone",
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "ElevenLabs",
        "said": "يُرسَل صوتك إلى ElevenLabs عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 22,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloudWarnedTranscribing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": "تستخدم الخدمة صوتك لتدريب نماذجها افتراضيًا. لإيقاف ذلك، عطِّل هذا الخيار في قائمة ملفك الشخصي: Terms and privacy → Data use → Improve the models for everyone",
        "word": "جارٍ تحويل الكلام إلى نص…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "ElevenLabs",
        "said": "يُرسَل صوتك إلى ElevenLabs عند انتهاء الإملاء"
      },
      "panel": null,
      "place": "above",
      "round": 23,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "copyFailed": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "نسخ",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "تراجع عن الإدراج",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "copy-failed",
          "text": "تعذّر نسخ النص. حاول مرة أخرى."
        },
        "state": "text",
        "text": {
          "arabic": true,
          "masked": false,
          "rtl": true,
          "text": "شكرًا على التحديث. سأرسل الاستمارة الموقّعة صباح يوم الخميس، وستصل النسختان اللتان تحدثنا عنهما بالبريد في الأسبوع المقبل."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 11,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "deviceListening": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "جارٍ الاستماع…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": {
        "capped": true,
        "kind": "device",
        "name": "Whisper Large v3",
        "said": "يكتب Whisper Large v3 ما تقوله"
      },
      "panel": null,
      "place": "above",
      "round": 30,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "deviceNothing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": "لم يُسمع شيء بعد",
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "لم يُسمع شيء بعد",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": {
        "capped": true,
        "kind": "device",
        "name": "Whisper Large v3",
        "said": "يكتب Whisper Large v3 ما تقوله"
      },
      "panel": null,
      "place": "above",
      "round": 31,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "deviceOwn": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "جارٍ الاستماع…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": {
        "capped": true,
        "kind": "device",
        "name": "whisper-large-v3-turbo-german-and-french-finetune-q5_k_m",
        "said": "يكتب whisper-large-v3-turbo-german-and-french-finetune-q5_k_m ما تقوله"
      },
      "panel": null,
      "place": "above",
      "round": 33,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "deviceTranscribing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "جارٍ تحويل الكلام إلى نص…"
      },
      "mark": {
        "capped": true,
        "kind": "device",
        "name": "Whisper Large v3",
        "said": "يكتب Whisper Large v3 ما تقوله"
      },
      "panel": null,
      "place": "above",
      "round": 32,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "fault": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "fault",
          "text": "توقف الإملاء بسبب خطأ. حاول مرة أخرى."
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 18,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "heardNothing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "listen",
            "kind": "bar",
            "label": "إعادة الاستماع",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "nothing",
          "text": "لم يُسمع شيء. هل يعمل الميكروفون؟"
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 13,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "hidden": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 1,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "listening": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "جارٍ الاستماع…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 2,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "long": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "نسخ",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "تراجع عن الإدراج",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": null,
        "state": "text",
        "text": {
          "arabic": true,
          "masked": false,
          "rtl": true,
          "text": "شكرًا على التحديث. سأرسل الاستمارة الموقّعة صباح يوم الخميس، وستصل النسختان اللتان تحدثنا عنهما بالبريد في الأسبوع المقبل. شكرًا على التحديث. سأرسل الاستمارة الموقّعة صباح يوم الخميس، وستصل النسختان اللتان تحدثنا عنهما بالبريد في الأسبوع المقبل. شكرًا على التحديث. سأرسل الاستمارة الموقّعة صباح يوم الخميس، وستصل النسختان اللتان تحدثنا عنهما بالبريد في الأسبوع المقبل."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 6,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "noFieldHere": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "نسخ",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "تراجع عن الإدراج",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "no-field-here",
          "text": "لم يُكتب النص كاملًا. انسخه من هنا."
        },
        "state": "text",
        "text": {
          "arabic": true,
          "masked": false,
          "rtl": true,
          "text": "شكرًا على التحديث. سأرسل الاستمارة الموقّعة صباح يوم الخميس، وستصل النسختان اللتان تحدثنا عنهما بالبريد في الأسبوع المقبل."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 10,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "noModel": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "تنزيل · 776 ميغابايت",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "no-model",
          "text": "لا يوجد نموذج للغة العربية بعد"
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 15,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "nothing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": "لم يُسمع شيء بعد",
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "quiet": "لم يُسمع شيء بعد",
        "said": "لم يُسمع شيء بعد",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "جارٍ الاستماع…"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 3,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "password": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "تراجع عن الإدراج",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "password",
          "text": "كُتب في حقل كلمة مرور، فلا يُحفَظ ولا يُنسَخ."
        },
        "state": "text",
        "text": {
          "arabic": false,
          "masked": true,
          "rtl": false,
          "text": "••••••••"
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 12,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "stopped": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "نسخ",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "تراجع عن الإدراج",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "stopped",
          "text": "توقفت كتابة النص قبل اكتمالها. انسخه كاملًا من هنا أو من السجل."
        },
        "state": "text",
        "text": {
          "arabic": true,
          "masked": false,
          "rtl": true,
          "text": "شكرًا على التحديث. سأرسل الاستمارة الموقّعة صباح يوم الخميس، وستصل النسختان اللتان تحدثنا عنهما بالبريد في الأسبوع المقبل."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 8,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "stoppedHere": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "نسخ",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "تراجع عن الإدراج",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "stopped-here",
          "text": "توقفت كتابة النص قبل اكتمالها. انسخه كاملًا من هنا."
        },
        "state": "text",
        "text": {
          "arabic": true,
          "masked": false,
          "rtl": true,
          "text": "شكرًا على التحديث. سأرسل الاستمارة الموقّعة صباح يوم الخميس، وستصل النسختان اللتان تحدثنا عنهما بالبريد في الأسبوع المقبل."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 9,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "taken": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "taken",
          "text": "يحمل ملف آخر في مجلد النماذج اسم هذا النموذج، فلم يُنزَّل شيء."
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 17,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "text": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "نسخ",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "تراجع عن الإدراج",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": null,
        "state": "text",
        "text": {
          "arabic": true,
          "masked": false,
          "rtl": true,
          "text": "شكرًا على التحديث. سأرسل الاستمارة الموقّعة صباح يوم الخميس، وستصل النسختان اللتان تحدثنا عنهما بالبريد في الأسبوع المقبل."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 5,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "transcribing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "إيقاف",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "جارٍ تحويل الكلام إلى نص…"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 4,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "undone": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "نسخ",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "تراجع عن الإدراج",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "إغلاق",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": null,
        "state": "text",
        "text": {
          "arabic": true,
          "masked": false,
          "rtl": true,
          "text": "شكرًا على التحديث. سأرسل الاستمارة الموقّعة صباح يوم الخميس، وستصل النسختان اللتان تحدثنا عنهما بالبريد في الأسبوع المقبل."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 7,
      "sounds": true,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    }
  },
  "en": {
    "cancelled": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "anyway",
            "kind": "bar",
            "label": "Transcribe anyway",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cancelled",
          "text": "Cancelled. Nothing was typed."
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 14,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "checking": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "checking",
          "text": "The chosen file is still being checked. Try again in a moment."
        },
        "mic": true,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 16,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloud-assemblyai": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Listening…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "AssemblyAI",
        "said": "Your voice goes to AssemblyAI when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 44,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloud-custom": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Listening…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Custom",
        "said": "Your voice goes to the address you type when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 36,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloud-elevenlabs": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Listening…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "ElevenLabs",
        "said": "Your voice goes to ElevenLabs when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 40,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloud-gemini": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Listening…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Gemini",
        "said": "Your voice goes to Gemini when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 42,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloud-groq": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Listening…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Your voice goes to Groq when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 34,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloud-openrouter": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Listening…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "OpenRouter",
        "said": "Your voice goes to OpenRouter when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 38,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudAccount": {
      "bar": {
        "acts": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "Try again",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "Use the local model",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "service",
            "kind": "bar",
            "label": "Open service",
            "on": true,
            "tone": "plain"
          }
        ],
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "The service asks for a step on its site, such as a verification, a payment method or a spending cap."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Your voice goes to Groq when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 28,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudKey": {
      "bar": {
        "acts": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "Try again",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "Use the local model",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "icon": "service_key",
            "id": "service",
            "kind": "bar",
            "label": "Open service",
            "on": true,
            "tone": "plain"
          }
        ],
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "The service refused the key. Check it on the key page."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Your voice goes to Groq when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 24,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudListening": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Listening…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Your voice goes to Groq when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 19,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudNet": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "Try again",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "Use the local model",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "Download · 776 MB",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "The service did not answer. Check the network and try again."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Your voice goes to Groq when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 25,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudNoLocal": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "Use the local model",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "Speech for this password box does not go to the cloud, and no local model is ready."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Your voice goes to Groq when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 29,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudNothing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": "Nothing heard yet",
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Nothing heard yet",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Your voice goes to Groq when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 20,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudOff": {
      "bar": {
        "acts": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "Try again",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "Use the local model",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "Download · 776 MB",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "service",
            "kind": "bar",
            "label": "Open service",
            "on": true,
            "tone": "plain"
          }
        ],
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "The service is off, so nothing was sent."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Your voice goes to Groq when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 26,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudTranscribing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcribing…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Your voice goes to Groq when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 21,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudTranscribing-assemblyai": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcribing…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "AssemblyAI",
        "said": "Your voice goes to AssemblyAI when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 45,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudTranscribing-custom": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcribing…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Custom",
        "said": "Your voice goes to the address you type when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 37,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudTranscribing-elevenlabs": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcribing…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "ElevenLabs",
        "said": "Your voice goes to ElevenLabs when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 41,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudTranscribing-gemini": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcribing…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Gemini",
        "said": "Your voice goes to Gemini when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 43,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudTranscribing-groq": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcribing…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Your voice goes to Groq when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 35,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudTranscribing-openrouter": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcribing…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "OpenRouter",
        "said": "Your voice goes to OpenRouter when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 39,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudUnseen": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "Try again",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "Use the local model",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "Download · 776 MB",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "The system did not say which box is in front, so nothing was sent. Try again."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Your voice goes to Groq when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 27,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudWarned": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Listening…, Trains its models on your voice by default. To stop it, turn off this switch in your profile menu: Terms and privacy → Data use → Improve the models for everyone",
        "state": "listening",
        "warn": "Trains its models on your voice by default. To stop it, turn off this switch in your profile menu: Terms and privacy → Data use → Improve the models for everyone",
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "ElevenLabs",
        "said": "Your voice goes to ElevenLabs when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 22,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloudWarnedTranscribing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": "Trains its models on your voice by default. To stop it, turn off this switch in your profile menu: Terms and privacy → Data use → Improve the models for everyone",
        "word": "Transcribing…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "ElevenLabs",
        "said": "Your voice goes to ElevenLabs when the dictation ends"
      },
      "panel": null,
      "place": "above",
      "round": 23,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "copyFailed": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copy",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Undo insert",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "copy-failed",
          "text": "The text could not be copied. Try again."
        },
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Thanks for the update. I will send the signed form on Thursday morning, and the two copies we talked about will follow by post next week."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 11,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "deviceListening": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Listening…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": {
        "capped": true,
        "kind": "device",
        "name": "Whisper Large v3",
        "said": "Whisper Large v3 writes what you say"
      },
      "panel": null,
      "place": "above",
      "round": 30,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "deviceNothing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": "Nothing heard yet",
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Nothing heard yet",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": {
        "capped": true,
        "kind": "device",
        "name": "Whisper Large v3",
        "said": "Whisper Large v3 writes what you say"
      },
      "panel": null,
      "place": "above",
      "round": 31,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "deviceOwn": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Listening…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": {
        "capped": true,
        "kind": "device",
        "name": "whisper-large-v3-turbo-german-and-french-finetune-q5_k_m",
        "said": "whisper-large-v3-turbo-german-and-french-finetune-q5_k_m writes what you say"
      },
      "panel": null,
      "place": "above",
      "round": 33,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "deviceTranscribing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcribing…"
      },
      "mark": {
        "capped": true,
        "kind": "device",
        "name": "Whisper Large v3",
        "said": "Whisper Large v3 writes what you say"
      },
      "panel": null,
      "place": "above",
      "round": 32,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "fault": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "fault",
          "text": "Dictation stopped after an error. Try again."
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 18,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "heardNothing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "listen",
            "kind": "bar",
            "label": "Listen again",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "nothing",
          "text": "Nothing heard. Is the microphone on?"
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 13,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "hidden": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 1,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "listening": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Listening…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 2,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "long": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copy",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Undo insert",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": null,
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Thanks for the update. I will send the signed form on Thursday morning, and the two copies we talked about will follow by post next week. Thanks for the update. I will send the signed form on Thursday morning, and the two copies we talked about will follow by post next week. Thanks for the update. I will send the signed form on Thursday morning, and the two copies we talked about will follow by post next week."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 6,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "noFieldHere": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copy",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Undo insert",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "no-field-here",
          "text": "Not all of the text was typed. Copy it from here."
        },
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Thanks for the update. I will send the signed form on Thursday morning, and the two copies we talked about will follow by post next week."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 10,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "noModel": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "Download · 776 MB",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "no-model",
          "text": "No model for English yet"
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 15,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "nothing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": "Nothing heard yet",
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "quiet": "Nothing heard yet",
        "said": "Nothing heard yet",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Listening…"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 3,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "password": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Undo insert",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "password",
          "text": "Typed into a password box. Not kept, no Copy."
        },
        "state": "text",
        "text": {
          "arabic": false,
          "masked": true,
          "rtl": false,
          "text": "••••••••"
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 12,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "stopped": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copy",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Undo insert",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "stopped",
          "text": "Typing stopped part way. Copy the whole text from here or from History."
        },
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Thanks for the update. I will send the signed form on Thursday morning, and the two copies we talked about will follow by post next week."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 8,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "stoppedHere": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copy",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Undo insert",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "stopped-here",
          "text": "Typing stopped part way. Copy the whole text from here."
        },
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Thanks for the update. I will send the signed form on Thursday morning, and the two copies we talked about will follow by post next week."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 9,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "taken": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "taken",
          "text": "Another file in the models folder has this model’s name, so nothing was downloaded."
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 17,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "text": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copy",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Undo insert",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": null,
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Thanks for the update. I will send the signed form on Thursday morning, and the two copies we talked about will follow by post next week."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 5,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "transcribing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Stop",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcribing…"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 4,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "undone": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copy",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Undo insert",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Close",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": null,
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Thanks for the update. I will send the signed form on Thursday morning, and the two copies we talked about will follow by post next week."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 7,
      "sounds": true,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    }
  },
  "fr": {
    "cancelled": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "anyway",
            "kind": "bar",
            "label": "Transcrire quand même",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cancelled",
          "text": "Annulé. Rien n’a été tapé."
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 14,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "checking": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "checking",
          "text": "Le fichier choisi est encore en cours de vérification. Réessayez dans un instant."
        },
        "mic": true,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 16,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloud-assemblyai": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Écoute…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "AssemblyAI",
        "said": "Votre voix partira vers AssemblyAI à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 44,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloud-custom": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Écoute…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Personnalisé",
        "said": "Votre voix partira vers l’adresse que vous saisissez à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 36,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloud-elevenlabs": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Écoute…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "ElevenLabs",
        "said": "Votre voix partira vers ElevenLabs à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 40,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloud-gemini": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Écoute…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Gemini",
        "said": "Votre voix partira vers Gemini à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 42,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloud-groq": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Écoute…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Votre voix partira vers Groq à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 34,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloud-openrouter": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Écoute…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "OpenRouter",
        "said": "Votre voix partira vers OpenRouter à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 38,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudAccount": {
      "bar": {
        "acts": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "Réessayer",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "Utiliser le modèle local",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "service",
            "kind": "bar",
            "label": "Ouvrir le service",
            "on": true,
            "tone": "plain"
          }
        ],
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "Le service demande une étape sur son site, comme une vérification, un moyen de paiement ou un plafond de dépenses."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Votre voix partira vers Groq à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 28,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudKey": {
      "bar": {
        "acts": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "Réessayer",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "Utiliser le modèle local",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "icon": "service_key",
            "id": "service",
            "kind": "bar",
            "label": "Ouvrir le service",
            "on": true,
            "tone": "plain"
          }
        ],
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "Le service a refusé la clé. Vérifiez-la sur la page de la clé."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Votre voix partira vers Groq à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 24,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudListening": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Écoute…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Votre voix partira vers Groq à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 19,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudNet": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "Réessayer",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "Utiliser le modèle local",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "Télécharger · 776 Mo",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "Le service n’a pas répondu. Vérifiez le réseau et réessayez."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Votre voix partira vers Groq à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 25,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudNoLocal": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "Utiliser le modèle local",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "Ce qui est dicté dans ce champ de mot de passe ne part pas vers le cloud, et aucun modèle local n’est prêt."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Votre voix partira vers Groq à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 29,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudNothing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": "Encore rien entendu",
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Encore rien entendu",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Votre voix partira vers Groq à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 20,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudOff": {
      "bar": {
        "acts": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "Réessayer",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "Utiliser le modèle local",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "Télécharger · 776 Mo",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "service",
            "kind": "bar",
            "label": "Ouvrir le service",
            "on": true,
            "tone": "plain"
          }
        ],
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "Le service est désactivé ; rien n’a été envoyé."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Votre voix partira vers Groq à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 26,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudTranscribing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcription…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Votre voix partira vers Groq à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 21,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudTranscribing-assemblyai": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcription…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "AssemblyAI",
        "said": "Votre voix partira vers AssemblyAI à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 45,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudTranscribing-custom": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcription…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Personnalisé",
        "said": "Votre voix partira vers l’adresse que vous saisissez à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 37,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudTranscribing-elevenlabs": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcription…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "ElevenLabs",
        "said": "Votre voix partira vers ElevenLabs à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 41,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudTranscribing-gemini": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcription…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Gemini",
        "said": "Votre voix partira vers Gemini à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 43,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudTranscribing-groq": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcription…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Votre voix partira vers Groq à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 35,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudTranscribing-openrouter": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcription…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "OpenRouter",
        "said": "Votre voix partira vers OpenRouter à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 39,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudUnseen": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "again",
            "kind": "bar",
            "label": "Réessayer",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "local",
            "kind": "local",
            "label": "Utiliser le modèle local",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "Télécharger · 776 Mo",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "cloud",
          "text": "Le système n’a pas indiqué quel champ est actif : rien n’a été envoyé. Réessayez."
        },
        "mic": false,
        "state": "note"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "Groq",
        "said": "Votre voix partira vers Groq à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 27,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudWarned": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Écoute…, Entraîne ses modèles sur votre voix par défaut. Pour arrêter cela, désactivez ce réglage dans le menu de votre profil : Terms and privacy → Data use → Improve the models for everyone",
        "state": "listening",
        "warn": "Entraîne ses modèles sur votre voix par défaut. Pour arrêter cela, désactivez ce réglage dans le menu de votre profil : Terms and privacy → Data use → Improve the models for everyone",
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "ElevenLabs",
        "said": "Votre voix partira vers ElevenLabs à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 22,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloudWarnedTranscribing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": "Entraîne ses modèles sur votre voix par défaut. Pour arrêter cela, désactivez ce réglage dans le menu de votre profil : Terms and privacy → Data use → Improve the models for everyone",
        "word": "Transcription…"
      },
      "mark": {
        "capped": false,
        "kind": "cloud",
        "name": "ElevenLabs",
        "said": "Votre voix partira vers ElevenLabs à la fin de la dictée"
      },
      "panel": null,
      "place": "above",
      "round": 23,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "copyFailed": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copier",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Annuler l’insertion",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "copy-failed",
          "text": "Le texte n’a pas pu être copié. Réessayez."
        },
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Merci pour la mise à jour. J’enverrai le formulaire signé jeudi matin, et les deux copies dont nous avons parlé suivront par la poste la semaine prochaine."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 11,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "deviceListening": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Écoute…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": {
        "capped": true,
        "kind": "device",
        "name": "Whisper Large v3",
        "said": "Whisper Large v3 transcrit ce que vous dites"
      },
      "panel": null,
      "place": "above",
      "round": 30,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "deviceNothing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": "Encore rien entendu",
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Encore rien entendu",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": {
        "capped": true,
        "kind": "device",
        "name": "Whisper Large v3",
        "said": "Whisper Large v3 transcrit ce que vous dites"
      },
      "panel": null,
      "place": "above",
      "round": 31,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "deviceOwn": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Écoute…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": {
        "capped": true,
        "kind": "device",
        "name": "whisper-large-v3-turbo-german-and-french-finetune-q5_k_m",
        "said": "whisper-large-v3-turbo-german-and-french-finetune-q5_k_m transcrit ce que vous dites"
      },
      "panel": null,
      "place": "above",
      "round": 33,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "deviceTranscribing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcription…"
      },
      "mark": {
        "capped": true,
        "kind": "device",
        "name": "Whisper Large v3",
        "said": "Whisper Large v3 transcrit ce que vous dites"
      },
      "panel": null,
      "place": "above",
      "round": 32,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "fault": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "fault",
          "text": "La dictée s’est arrêtée après une erreur. Réessayez."
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 18,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "heardNothing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "listen",
            "kind": "bar",
            "label": "Écouter de nouveau",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "nothing",
          "text": "Rien entendu. Le micro est-il allumé ?"
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 13,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "hidden": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 1,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "listening": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": null,
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Écoute…",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 2,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "long": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copier",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Annuler l’insertion",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": null,
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Merci pour la mise à jour. J’enverrai le formulaire signé jeudi matin, et les deux copies dont nous avons parlé suivront par la poste la semaine prochaine. Merci pour la mise à jour. J’enverrai le formulaire signé jeudi matin, et les deux copies dont nous avons parlé suivront par la poste la semaine prochaine. Merci pour la mise à jour. J’enverrai le formulaire signé jeudi matin, et les deux copies dont nous avons parlé suivront par la poste la semaine prochaine."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 6,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "noFieldHere": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copier",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Annuler l’insertion",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "no-field-here",
          "text": "Le texte n’a pas été tapé en entier. Copiez-le ici."
        },
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Merci pour la mise à jour. J’enverrai le formulaire signé jeudi matin, et les deux copies dont nous avons parlé suivront par la poste la semaine prochaine."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 10,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "noModel": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "Télécharger · 776 Mo",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "no-model",
          "text": "Aucun modèle en français pour l’instant"
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 15,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "nothing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": true,
            "tone": "primary"
          }
        ],
        "elapsedMs": 1200,
        "hint": "Encore rien entendu",
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "quiet": "Encore rien entendu",
        "said": "Encore rien entendu",
        "state": "listening",
        "warn": null,
        "waveMs": 300,
        "word": "Écoute…"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 3,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "password": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Annuler l’insertion",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "password",
          "text": "Tapé dans un champ de mot de passe. Non conservé, sans copie."
        },
        "state": "text",
        "text": {
          "arabic": false,
          "masked": true,
          "rtl": false,
          "text": "••••••••"
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 12,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "stopped": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copier",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Annuler l’insertion",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "stopped",
          "text": "La saisie s’est arrêtée en cours de route. Copiez le texte entier ici ou depuis l’historique."
        },
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Merci pour la mise à jour. J’enverrai le formulaire signé jeudi matin, et les deux copies dont nous avons parlé suivront par la poste la semaine prochaine."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 8,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "stoppedHere": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copier",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Annuler l’insertion",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "stopped-here",
          "text": "La saisie s’est arrêtée en cours de route. Copiez le texte entier ici."
        },
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Merci pour la mise à jour. J’enverrai le formulaire signé jeudi matin, et les deux copies dont nous avons parlé suivront par la poste la semaine prochaine."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 9,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "taken": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": {
          "id": "taken",
          "text": "Un autre fichier du dossier des modèles porte déjà ce nom ; rien n’a été téléchargé."
        },
        "mic": false,
        "state": "note"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 17,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "text": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copier",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Annuler l’insertion",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": null,
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Merci pour la mise à jour. J’enverrai le formulaire signé jeudi matin, et les deux copies dont nous avons parlé suivront par la poste la semaine prochaine."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 5,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "transcribing": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "cancel",
            "kind": "bar",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "stop",
            "kind": "bar",
            "label": "Arrêter",
            "on": false,
            "tone": "primary"
          }
        ],
        "state": "transcribing",
        "warn": null,
        "word": "Transcription…"
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 4,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "undone": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "bar",
            "label": "Copier",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "undo",
            "kind": "bar",
            "label": "Annuler l’insertion",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "close",
            "kind": "bar",
            "label": "Fermer",
            "on": true,
            "tone": "plain"
          }
        ],
        "hint": null,
        "state": "text",
        "text": {
          "arabic": false,
          "masked": false,
          "rtl": false,
          "text": "Merci pour la mise à jour. J’enverrai le formulaire signé jeudi matin, et les deux copies dont nous avons parlé suivront par la poste la semaine prochaine."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 7,
      "sounds": true,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    }
  }
};
