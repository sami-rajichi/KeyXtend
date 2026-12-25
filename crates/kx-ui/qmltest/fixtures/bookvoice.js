.pragma library
// Written by kx-ui's texts test; do not edit.
var views = {
  "ar": {
    "ask": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "رجوع",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "إغلاق",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 1,
            "id": "",
            "kind": "confirm",
            "label": "نعم",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "",
            "kind": "confirm",
            "label": "لا",
            "on": true,
            "tone": "plain"
          }
        ],
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "line": "هل تُحفَظ النماذج هنا؟ المتوفر 537 غيغابايت. D:\\KeyXtend\\models",
        "note": null,
        "page": "models",
        "pages": {
          "at": 0,
          "count": 2
        },
        "parts": [
          {
            "own": false,
            "text": "هل تُحفَظ النماذج هنا؟ المتوفر 537 غيغابايت. "
          },
          {
            "own": true,
            "text": "D:\\KeyXtend\\models"
          }
        ],
        "sheet": {
          "band": null,
          "find": {
            "aimed": false,
            "caret": 0,
            "chip": 1,
            "chips": [
              {
                "arg": 0,
                "id": "",
                "kind": "chip",
                "label": "الكل",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 1,
                "id": "",
                "kind": "chip",
                "label": "هذا الكمبيوتر",
                "on": true,
                "tone": "plain"
              }
            ],
            "hint": "ابحث عن نموذج",
            "id": "find",
            "name": "مكان تشغيل النموذج",
            "none": null,
            "said": {
              "arabic": false,
              "rtl": false,
              "text": ""
            }
          },
          "is": "models",
          "room": null,
          "rows": [
            {
              "fetch": null,
              "line": "528 ميغابايت",
              "marks": [
                {
                  "id": "default",
                  "text": "افتراضي"
                },
                {
                  "id": "download",
                  "text": "غير مُنزَّل"
                }
              ],
              "name": "Cohere Transcribe 2.0 Nano",
              "tick": true
            },
            {
              "fetch": null,
              "line": "2,35 غيغابايت",
              "marks": [
                {
                  "id": "download",
                  "text": "غير مُنزَّل"
                }
              ],
              "name": "Cohere Transcribe 2.0",
              "tick": false
            },
            {
              "fetch": null,
              "line": "1,16 غيغابايت",
              "marks": [
                {
                  "id": "download",
                  "text": "غير مُنزَّل"
                }
              ],
              "name": "Whisper Large v3",
              "tick": false
            },
            {
              "fetch": null,
              "line": "620 ميغابايت",
              "marks": [
                {
                  "id": "download",
                  "text": "غير مُنزَّل"
                }
              ],
              "name": "Whisper Large v3 Turbo",
              "tick": false
            }
          ],
          "slow": null,
          "untested": null
        },
        "sub": "للغة العربية",
        "ticked": 1,
        "title": "النماذج",
        "top": {
          "id": "best",
          "name": "Cohere Transcribe 2.0 Nano",
          "text": "النموذج المُوصى به للغة العربية:"
        },
        "window": "إعدادات الإملاء في KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "card": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "رجوع",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "إغلاق",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "",
            "kind": "confirm",
            "label": "إلغاء",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 1,
            "id": "",
            "kind": "confirm",
            "label": "تأكيد",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "line": "يُرسَل صوتك إلى العنوان الذي تكتبه عند انتهاء الإملاء، مع مفتاحك الخاص واللغة واسم النموذج، ولا يُرسَل شيء وأنت تتكلم. ينتهي الإملاء بنقرة منك، أو عند بلوغ أقصى مدة له، أو بعد صمت إذا اخترت ذلك.",
        "note": null,
        "page": "card",
        "pages": {
          "at": 1,
          "count": 2
        },
        "sheet": {
          "facts": [
            {
              "id": "free",
              "label": "الحصة المجانية",
              "said": "الحصة المجانية، غير معروف، ويتوقف على الخدمة",
              "value": {
                "parts": [
                  {
                    "own": false,
                    "text": "غير معروف، ويتوقف على الخدمة"
                  }
                ],
                "text": "غير معروف، ويتوقف على الخدمة"
              },
              "warn": false
            },
            {
              "id": "light",
              "label": "استخدام خفيف · 15 ساعة شهريًا",
              "said": "استخدام خفيف · 15 ساعة شهريًا، غير معروف، ويتوقف على الخدمة",
              "value": {
                "parts": [
                  {
                    "own": false,
                    "text": "غير معروف، ويتوقف على الخدمة"
                  }
                ],
                "text": "غير معروف، ويتوقف على الخدمة"
              },
              "warn": false
            },
            {
              "id": "heavy",
              "label": "استخدام مكثّف · 60 ساعة شهريًا",
              "said": "استخدام مكثّف · 60 ساعة شهريًا، غير معروف، ويتوقف على الخدمة",
              "value": {
                "parts": [
                  {
                    "own": false,
                    "text": "غير معروف، ويتوقف على الخدمة"
                  }
                ],
                "text": "غير معروف، ويتوقف على الخدمة"
              },
              "warn": false
            }
          ],
          "is": "card",
          "read": {
            "link": null,
            "old": null,
            "said": "قُرئت هذه المعلومات في 17/11/2026.",
            "text": "قُرئت هذه المعلومات في 17/11/2026."
          },
          "untested": null,
          "warn": null
        },
        "sub": "اقرأ هذا قبل التفعيل",
        "ticked": 0,
        "title": "عنوان مخصّص",
        "top": null,
        "window": "إعدادات الإملاء في KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "cloud": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "رجوع",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "إغلاق",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "facts",
            "kind": "service",
            "label": "المعلومات",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "lines",
            "kind": "service",
            "label": "المفتاح والنموذج",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "remove",
            "kind": "service",
            "label": "إزالة المفتاح",
            "on": false,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "off",
            "kind": "service",
            "label": "تعطيل",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "on",
            "kind": "service",
            "label": "تفعيل",
            "on": false,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "line": null,
        "note": null,
        "page": "cloud",
        "pages": {
          "at": 1,
          "count": 6
        },
        "sheet": {
          "is": "cloud",
          "off": null,
          "rows": [
            {
              "line": "عنوان HTTPS ونموذج ومفتاح تكتبها بنفسك",
              "marks": [
                {
                  "id": "off",
                  "text": "معطّلة"
                }
              ],
              "name": "عنوان مخصّص",
              "tag": null,
              "tick": false
            }
          ],
          "switch": {
            "kind": "cloud",
            "label": "استخدام الخدمات السحابية",
            "on": true,
            "value": "مفعّل"
          }
        },
        "sub": "بمفتاحك الخاص · لا يُرسَل أي صوت قبل انتهاء الإملاء",
        "ticked": 0,
        "title": "الخدمات السحابية",
        "top": null,
        "window": "إعدادات الإملاء في KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "compare": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "رجوع",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "إغلاق",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "summary",
            "kind": "button",
            "label": "الملخّص",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "",
            "kind": "compare",
            "label": "بدء القراءة",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "line": "النماذج المحدَّدة: 2 من 2 · المعالج",
        "note": null,
        "page": "compare",
        "pages": {
          "at": 0,
          "count": 1
        },
        "sheet": {
          "fetch": "لمقارنة نموذج على هذا الكمبيوتر، نزِّله أولًا من صفحة النماذج.",
          "find": {
            "aimed": false,
            "caret": 0,
            "chip": 0,
            "chips": [
              {
                "arg": 0,
                "id": "",
                "kind": "chip",
                "label": "الكل",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 1,
                "id": "",
                "kind": "chip",
                "label": "هذا الكمبيوتر",
                "on": true,
                "tone": "plain"
              }
            ],
            "hint": "ابحث عن نموذج",
            "id": "find",
            "name": "مكان تشغيل النموذج",
            "none": null,
            "said": {
              "arabic": false,
              "rtl": false,
              "text": ""
            }
          },
          "intro": "اقرأ هذا النص بصوت عالٍ مرة واحدة، ثم يكتبه كل نموذج محدَّد، واحدًا تلو الآخر.",
          "is": "ready",
          "list": "نصوص للقراءة",
          "pick": 0,
          "picks": [
            {
              "name": "Cohere Transcribe 2.0 Nano",
              "said": "Cohere Transcribe 2.0 Nano",
              "service": "",
              "tick": true
            },
            {
              "name": "Cohere Transcribe 2.0",
              "said": "Cohere Transcribe 2.0",
              "service": "",
              "tick": true
            }
          ],
          "send": null,
          "text": "يغادر قطار المساء في السابعة والربع. يُرجى إحضار معطف دافئ وشطيرتين والمظلة الزرقاء، لأن الطقس على الساحل يتغير بسرعة.",
          "texts": [
            {
              "arg": 0,
              "id": "",
              "kind": "text",
              "label": "الحياة اليومية",
              "on": true,
              "tone": "plain"
            },
            {
              "arg": 1,
              "id": "",
              "kind": "text",
              "label": "أسماء وأماكن",
              "on": true,
              "tone": "plain"
            },
            {
              "arg": 2,
              "id": "",
              "kind": "text",
              "label": "أرقام",
              "on": true,
              "tone": "plain"
            },
            {
              "arg": 3,
              "id": "",
              "kind": "text",
              "label": "سؤال",
              "on": true,
              "tone": "plain"
            },
            {
              "arg": 4,
              "id": "",
              "kind": "text",
              "label": "كلمات تقنية",
              "on": true,
              "tone": "plain"
            }
          ]
        },
        "sub": "للغة العربية",
        "ticked": 2,
        "title": "مقارنة النماذج",
        "top": null,
        "window": "إعدادات الإملاء في KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "device": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "رجوع",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "إغلاق",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "check",
            "kind": "button",
            "label": "فحص",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "use",
            "kind": "button",
            "label": "استخدام",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "line": null,
        "note": null,
        "page": "device",
        "pages": {
          "at": 0,
          "count": 1
        },
        "sheet": {
          "is": "device",
          "rows": [
            {
              "check": null,
              "kind": "auto",
              "line": "يُستخدم المعالج إلى أن تنجح إحدى البطاقات في الفحص",
              "mark": {
                "id": "used",
                "text": "قيد الاستخدام"
              },
              "name": "تلقائي",
              "tick": false,
              "used": true
            },
            {
              "check": null,
              "kind": "cpu",
              "line": "6 أنوية · ذاكرة 32 غيغابايت، المتوفر 16 غيغابايت",
              "mark": null,
              "name": "المعالج",
              "tick": false,
              "used": false
            },
            {
              "check": null,
              "kind": "card",
              "line": "بطاقة الرسوميات · 8 غيغابايت، المتوفر 4 غيغابايت",
              "mark": {
                "id": "passed",
                "text": "نجح الفحص · أسرع 6 مرات"
              },
              "name": "بطاقة رسوميات، 8 غيغابايت",
              "tick": true,
              "used": false
            }
          ]
        },
        "sub": "تُفحَص البطاقات قبل استخدامها",
        "ticked": 1,
        "title": "وحدة المعالجة",
        "top": null,
        "window": "إعدادات الإملاء في KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "file": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "رجوع",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "إغلاق",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "delete",
            "kind": "button",
            "label": "حذف الملف",
            "on": true,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "button",
            "label": "تنزيل",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "use",
            "kind": "button",
            "label": "استخدامه لهذه اللغة",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "line": null,
        "note": null,
        "page": "models",
        "pages": {
          "at": 1,
          "count": 2
        },
        "sheet": {
          "band": null,
          "find": {
            "aimed": false,
            "caret": 0,
            "chip": 1,
            "chips": [
              {
                "arg": 0,
                "id": "",
                "kind": "chip",
                "label": "الكل",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 1,
                "id": "",
                "kind": "chip",
                "label": "هذا الكمبيوتر",
                "on": true,
                "tone": "plain"
              }
            ],
            "hint": "ابحث عن نموذج",
            "id": "find",
            "name": "مكان تشغيل النموذج",
            "none": null,
            "said": {
              "arabic": false,
              "rtl": false,
              "text": ""
            }
          },
          "is": "models",
          "room": {
            "buttons": [
              {
                "arg": 0,
                "id": "change",
                "kind": "button",
                "label": "تغيير",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "open",
                "kind": "button",
                "label": "فتح",
                "on": true,
                "tone": "plain"
              }
            ],
            "parts": [
              {
                "own": false,
                "text": "مجلد النماذج: "
              },
              {
                "own": true,
                "text": "D:\\KeyXtend\\models"
              },
              {
                "own": false,
                "text": " · 537 غيغابايت متوفرة"
              }
            ],
            "text": "مجلد النماذج: D:\\KeyXtend\\models · 537 غيغابايت متوفرة"
          },
          "rows": [
            {
              "fetch": null,
              "line": "2,19 غيغابايت",
              "marks": [
                {
                  "id": "used",
                  "text": "قيد الاستخدام"
                }
              ],
              "name": "Qwen3-ASR 1.7B",
              "tick": false
            },
            {
              "fetch": null,
              "line": "194 ميغابايت",
              "marks": [
                {
                  "id": "ready",
                  "text": "جاهز"
                }
              ],
              "name": "Whisper Small",
              "tick": true
            },
            {
              "fetch": null,
              "line": "850 ميغابايت",
              "marks": [
                {
                  "id": "download",
                  "text": "غير مُنزَّل"
                }
              ],
              "name": "Qwen3-ASR 0.6B",
              "tick": false
            },
            {
              "fetch": null,
              "line": "557 ميغابايت",
              "marks": [
                {
                  "id": "download",
                  "text": "غير مُنزَّل"
                }
              ],
              "name": "Rumble 2 Flash",
              "tick": false
            }
          ],
          "slow": null,
          "untested": null
        },
        "sub": "للغة العربية",
        "ticked": 1,
        "title": "النماذج",
        "top": {
          "id": "best",
          "name": "Cohere Transcribe 2.0 Nano",
          "text": "النموذج المُوصى به للغة العربية:"
        },
        "window": "إعدادات الإملاء في KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "history": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "رجوع",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "إغلاق",
          "on": true,
          "tone": "plain"
        },
        "extra": {
          "arg": 0,
          "id": "delete-all",
          "kind": "button",
          "label": "حذف الكل",
          "on": true,
          "tone": "plain"
        },
        "foot": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "button",
            "label": "نسخ",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "pin",
            "kind": "button",
            "label": "تثبيت",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "delete",
            "kind": "button",
            "label": "حذف",
            "on": true,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "insert",
            "kind": "button",
            "label": "إدراج",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "line": null,
        "note": null,
        "page": "history",
        "pages": {
          "at": 0,
          "count": 1
        },
        "sheet": {
          "empty": null,
          "is": "history",
          "rows": [
            {
              "arabic": true,
              "id": 1,
              "meta": "اليوم 10:42 · العربية · Cohere Transcribe 2.0 Nano",
              "name": "أحضر الخبز والحليب من فضلك.، اليوم 10:42 · العربية · Cohere Transcribe 2.0 Nano",
              "pinned": false,
              "rtl": true,
              "text": "أحضر الخبز والحليب من فضلك.",
              "tick": null
            },
            {
              "arabic": true,
              "id": 0,
              "meta": "اليوم 10:41 · العربية · Cohere Transcribe 2.0 Nano",
              "name": "الغداء ظهر يوم الجمعة.، اليوم 10:41 · العربية · Cohere Transcribe 2.0 Nano، محدّد رقم 1",
              "pinned": false,
              "rtl": true,
              "text": "الغداء ظهر يوم الجمعة.",
              "tick": 1
            }
          ],
          "unpin": false
        },
        "sub": "نصان · الأحدث أولًا",
        "ticked": 1,
        "title": "السجل",
        "top": null,
        "window": "إعدادات الإملاء في KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "home": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": null,
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "إغلاق",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "again",
            "kind": "button",
            "label": "إعادة المحاولة",
            "on": false,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "line": "يعيد تحويل آخر تسجيل إلى نص بالاختيارات المحددة هنا.",
        "note": null,
        "page": "home",
        "pages": {
          "at": 0,
          "count": 2
        },
        "sheet": {
          "is": "home",
          "rows": [
            {
              "label": "النماذج",
              "tab": "models",
              "value": "Cohere Transcribe 2.0 Nano"
            },
            {
              "label": "الخدمات السحابية",
              "tab": "cloud",
              "value": "معطّل"
            },
            {
              "label": "وحدة المعالجة",
              "tab": "device",
              "value": "تلقائي (المعالج)"
            },
            {
              "label": "مقارنة النماذج",
              "tab": "compare",
              "value": "لم تُجرَ أي مقارنة بعد"
            },
            {
              "label": "السجل",
              "tab": "history",
              "value": "لا نصوص"
            }
          ]
        },
        "sub": "اللغة: العربية",
        "ticked": 0,
        "title": "إملاء",
        "top": null,
        "window": "إعدادات الإملاء في KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "key": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "رجوع",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "إغلاق",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "facts",
            "kind": "service",
            "label": "المعلومات",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "remove",
            "kind": "service",
            "label": "إزالة المفتاح",
            "on": true,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "off",
            "kind": "service",
            "label": "تعطيل",
            "on": true,
            "tone": "plain"
          }
        ],
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "line": "يُحفَظ المفتاح مشفّرًا على هذا الكمبيوتر ولا يُعرض أبدًا.",
        "note": null,
        "page": "service",
        "pages": {
          "at": 0,
          "count": 1
        },
        "sheet": {
          "address": {
            "at": 0,
            "buttons": [
              {
                "arg": 0,
                "id": "address",
                "kind": "paste",
                "label": "لصق",
                "name": "لصق العنوان",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "address",
                "kind": "save",
                "label": "حفظ",
                "name": "حفظ العنوان",
                "on": false,
                "tone": "plain"
              }
            ],
            "caption": "العنوان",
            "dots": 0,
            "fault": null,
            "hint": "عنوان خدمتك، مثل https://example.com/v1/audio/transcriptions",
            "id": "address",
            "mask": null,
            "text": "",
            "typed": 0,
            "typing": true
          },
          "check": {
            "id": "no-test",
            "text": "لا يوجد اختبار مسبق لهذه الخدمة، فسيُختبر المفتاح عند أول إملاء.",
            "warns": false,
            "works": false
          },
          "is": "service",
          "keep": null,
          "key": {
            "at": 0,
            "buttons": [
              {
                "arg": 0,
                "id": "key",
                "kind": "paste",
                "label": "لصق",
                "name": "لصق المفتاح",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "key",
                "kind": "save",
                "label": "حفظ",
                "name": "حفظ المفتاح",
                "on": false,
                "tone": "plain"
              }
            ],
            "caption": "المفتاح",
            "dots": 24,
            "fault": null,
            "hint": "اكتب مفتاحك أو الصقه",
            "id": "key",
            "mask": "••••••••",
            "text": "",
            "typed": 0,
            "typing": false
          },
          "link": null,
          "model": {
            "at": 0,
            "buttons": [
              {
                "arg": 0,
                "id": "model",
                "kind": "paste",
                "label": "لصق",
                "name": "لصق النموذج",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "model",
                "kind": "save",
                "label": "حفظ",
                "name": "حفظ النموذج",
                "on": false,
                "tone": "plain"
              }
            ],
            "caption": "نموذج آخر",
            "dots": 0,
            "fault": null,
            "hint": "معرّف النموذج من صفحة الخدمة",
            "id": "model",
            "mask": null,
            "text": "",
            "typed": 0,
            "typing": false
          },
          "order": [
            "address",
            "model",
            "key"
          ]
        },
        "sub": "يلزم عنوان",
        "ticked": 0,
        "title": "عنوان مخصّص",
        "top": null,
        "window": "إعدادات الإملاء في KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "listens": {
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
        "elapsedMs": 7000,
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
        "name": "Cohere Nano",
        "said": "يكتب Cohere Nano ما تقوله"
      },
      "panel": null,
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "models": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "رجوع",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "إغلاق",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "delete",
            "kind": "button",
            "label": "حذف الملف",
            "on": false,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "button",
            "label": "تنزيل",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "use",
            "kind": "button",
            "label": "استخدامه لهذه اللغة",
            "on": false,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "line": null,
        "note": null,
        "page": "models",
        "pages": {
          "at": 1,
          "count": 2
        },
        "sheet": {
          "band": null,
          "find": {
            "aimed": false,
            "caret": 0,
            "chip": 1,
            "chips": [
              {
                "arg": 0,
                "id": "",
                "kind": "chip",
                "label": "الكل",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 1,
                "id": "",
                "kind": "chip",
                "label": "هذا الكمبيوتر",
                "on": true,
                "tone": "plain"
              }
            ],
            "hint": "ابحث عن نموذج",
            "id": "find",
            "name": "مكان تشغيل النموذج",
            "none": null,
            "said": {
              "arabic": false,
              "rtl": false,
              "text": ""
            }
          },
          "is": "models",
          "room": {
            "buttons": [
              {
                "arg": 0,
                "id": "change",
                "kind": "button",
                "label": "تغيير",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "open",
                "kind": "button",
                "label": "فتح",
                "on": true,
                "tone": "plain"
              }
            ],
            "parts": [
              {
                "own": false,
                "text": "مجلد النماذج: "
              },
              {
                "own": true,
                "text": "D:\\KeyXtend\\models"
              },
              {
                "own": false,
                "text": " · 537 غيغابايت متوفرة"
              }
            ],
            "text": "مجلد النماذج: D:\\KeyXtend\\models · 537 غيغابايت متوفرة"
          },
          "rows": [
            {
              "fetch": null,
              "line": "2,19 غيغابايت",
              "marks": [
                {
                  "id": "used",
                  "text": "قيد الاستخدام"
                }
              ],
              "name": "Qwen3-ASR 1.7B",
              "tick": false
            },
            {
              "fetch": null,
              "line": "194 ميغابايت",
              "marks": [
                {
                  "id": "download",
                  "text": "غير مُنزَّل"
                }
              ],
              "name": "Whisper Small",
              "tick": true
            },
            {
              "fetch": null,
              "line": "850 ميغابايت",
              "marks": [
                {
                  "id": "download",
                  "text": "غير مُنزَّل"
                }
              ],
              "name": "Qwen3-ASR 0.6B",
              "tick": false
            },
            {
              "fetch": null,
              "line": "557 ميغابايت",
              "marks": [
                {
                  "id": "download",
                  "text": "غير مُنزَّل"
                }
              ],
              "name": "Rumble 2 Flash",
              "tick": false
            }
          ],
          "slow": null,
          "untested": null
        },
        "sub": "للغة العربية",
        "ticked": 1,
        "title": "النماذج",
        "top": {
          "id": "best",
          "name": "Cohere Transcribe 2.0 Nano",
          "text": "النموذج المُوصى به للغة العربية:"
        },
        "window": "إعدادات الإملاء في KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "no-model": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "تنزيل · 528 ميغابايت",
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
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "options": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "رجوع",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "إغلاق",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [],
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "line": "تُطبَّق التغييرات فورًا.",
        "note": null,
        "page": "options",
        "pages": {
          "at": 0,
          "count": 5
        },
        "sheet": {
          "is": "options",
          "rows": [
            {
              "chips": null,
              "key": "sounds",
              "kind": "switch",
              "label": "صوتا البدء والإيقاف",
              "live": true,
              "on": true,
              "steps": null,
              "value": "مفعّل"
            },
            {
              "chips": null,
              "key": "silence_stop",
              "kind": "switch",
              "label": "الإيقاف بعد الصمت",
              "live": true,
              "on": true,
              "steps": null,
              "value": "مفعّل"
            },
            {
              "chips": null,
              "key": "silence_stop_s",
              "kind": "number",
              "label": "مدة الصمت قبل الإيقاف",
              "live": true,
              "on": false,
              "steps": {
                "high": false,
                "low": false,
                "minus": "أقل: مدة الصمت قبل الإيقاف",
                "plus": "أكثر: مدة الصمت قبل الإيقاف"
              },
              "value": "3 ثوانٍ"
            },
            {
              "chips": null,
              "key": "done_ms",
              "kind": "number",
              "label": "مدة بقاء النص على الشريط",
              "live": true,
              "on": false,
              "steps": {
                "high": false,
                "low": false,
                "minus": "أقل: مدة بقاء النص على الشريط",
                "plus": "أكثر: مدة بقاء النص على الشريط"
              },
              "value": "9 ثوانٍ"
            },
            {
              "chips": null,
              "key": "place",
              "kind": "choice",
              "label": "موضع الشريط",
              "live": true,
              "on": false,
              "steps": {
                "high": false,
                "low": true,
                "minus": "أقل: موضع الشريط",
                "plus": "أكثر: موضع الشريط"
              },
              "value": "فوق لوحة المفاتيح"
            }
          ]
        },
        "sub": "لجميع اللغات",
        "ticked": 0,
        "title": "الخيارات",
        "top": null,
        "window": "إعدادات الإملاء في KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "service": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "رجوع",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "إغلاق",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "facts",
            "kind": "service",
            "label": "المعلومات",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "lines",
            "kind": "service",
            "label": "المفتاح والنموذج",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "remove",
            "kind": "service",
            "label": "إزالة المفتاح",
            "on": false,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "off",
            "kind": "service",
            "label": "تعطيل",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "on",
            "kind": "service",
            "label": "تفعيل",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": true,
          "name": "العربية",
          "rtl": true
        },
        "line": null,
        "note": null,
        "page": "cloud",
        "pages": {
          "at": 0,
          "count": 3
        },
        "sheet": {
          "is": "cloud",
          "off": null,
          "rows": [
            {
              "line": "مجانًا: ساعتان أو 100 طلب يوميًا، أيهما أسبق",
              "marks": [
                {
                  "id": "off",
                  "text": "معطّلة"
                }
              ],
              "name": "Groq",
              "tag": null,
              "tick": false
            },
            {
              "line": "عنوان HTTPS ونموذج ومفتاح تكتبها بنفسك",
              "marks": [
                {
                  "id": "off",
                  "text": "معطّلة"
                }
              ],
              "name": "عنوان مخصّص",
              "tag": null,
              "tick": true
            }
          ],
          "switch": {
            "kind": "cloud",
            "label": "استخدام الخدمات السحابية",
            "on": true,
            "value": "مفعّل"
          }
        },
        "sub": "بمفتاحك الخاص · لا يُرسَل أي صوت قبل انتهاء الإملاء",
        "ticked": 1,
        "title": "الخدمات السحابية",
        "top": null,
        "window": "إعدادات الإملاء في KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "تم النسخ",
        "gear": "إعدادات الإملاء",
        "timer": "%1:%2",
        "title": "إملاء",
        "window": "شريط الإملاء في KeyXtend"
      }
    },
    "typed": {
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
          "text": "الغداء ظهر يوم الجمعة."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 0,
      "sounds": false,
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
    "ask": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Back",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Close",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 1,
            "id": "",
            "kind": "confirm",
            "label": "Yes",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "",
            "kind": "confirm",
            "label": "No",
            "on": true,
            "tone": "plain"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "line": "Keep models here? 537 GB free. D:\\KeyXtend\\models",
        "note": null,
        "page": "models",
        "pages": {
          "at": 0,
          "count": 3
        },
        "parts": [
          {
            "own": false,
            "text": "Keep models here? 537 GB free. "
          },
          {
            "own": true,
            "text": "D:\\KeyXtend\\models"
          }
        ],
        "sheet": {
          "band": null,
          "find": {
            "aimed": false,
            "caret": 0,
            "chip": 1,
            "chips": [
              {
                "arg": 0,
                "id": "",
                "kind": "chip",
                "label": "All",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 1,
                "id": "",
                "kind": "chip",
                "label": "This PC",
                "on": true,
                "tone": "plain"
              }
            ],
            "hint": "Search models",
            "id": "find",
            "name": "Where the model runs",
            "none": null,
            "said": {
              "arabic": false,
              "rtl": false,
              "text": ""
            }
          },
          "is": "models",
          "room": null,
          "rows": [
            {
              "fetch": null,
              "line": "528 MB",
              "marks": [
                {
                  "id": "default",
                  "text": "Default"
                },
                {
                  "id": "download",
                  "text": "Not downloaded"
                }
              ],
              "name": "Cohere Transcribe 2.0 Nano",
              "tick": true
            },
            {
              "fetch": null,
              "line": "740 MB",
              "marks": [
                {
                  "id": "download",
                  "text": "Not downloaded"
                }
              ],
              "name": "Parakeet TDT 0.6b v3",
              "tick": false
            },
            {
              "fetch": null,
              "line": "194 MB",
              "marks": [
                {
                  "id": "download",
                  "text": "Not downloaded"
                }
              ],
              "name": "Whisper Small",
              "tick": false
            },
            {
              "fetch": null,
              "line": "2.35 GB",
              "marks": [
                {
                  "id": "download",
                  "text": "Not downloaded"
                }
              ],
              "name": "Cohere Transcribe 2.0",
              "tick": false
            }
          ],
          "slow": null,
          "untested": null
        },
        "sub": "For English",
        "ticked": 1,
        "title": "Models",
        "top": {
          "id": "best",
          "name": "Cohere Transcribe 2.0 Nano",
          "text": "Recommended for English:"
        },
        "window": "KeyXtend dictation settings"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "card": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Back",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Close",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "",
            "kind": "confirm",
            "label": "Cancel",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 1,
            "id": "",
            "kind": "confirm",
            "label": "Confirm",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "line": "Your voice goes to the address you type when a dictation ends, with your own key, the language and the model’s name; nothing goes while you speak. A dictation ends at your click, at the longest time, or after a silence if you chose that.",
        "note": null,
        "page": "card",
        "pages": {
          "at": 1,
          "count": 2
        },
        "sheet": {
          "facts": [
            {
              "id": "free",
              "label": "Free allowance",
              "said": "Free allowance, Unknown; it depends on the service",
              "value": {
                "parts": [
                  {
                    "own": false,
                    "text": "Unknown; it depends on the service"
                  }
                ],
                "text": "Unknown; it depends on the service"
              },
              "warn": false
            },
            {
              "id": "light",
              "label": "Light use · 15 hours a month",
              "said": "Light use · 15 hours a month, Unknown; it depends on the service",
              "value": {
                "parts": [
                  {
                    "own": false,
                    "text": "Unknown; it depends on the service"
                  }
                ],
                "text": "Unknown; it depends on the service"
              },
              "warn": false
            },
            {
              "id": "heavy",
              "label": "Heavy use · 60 hours a month",
              "said": "Heavy use · 60 hours a month, Unknown; it depends on the service",
              "value": {
                "parts": [
                  {
                    "own": false,
                    "text": "Unknown; it depends on the service"
                  }
                ],
                "text": "Unknown; it depends on the service"
              },
              "warn": false
            }
          ],
          "is": "card",
          "read": {
            "link": null,
            "old": null,
            "said": "Facts read on 17/11/2026.",
            "text": "Facts read on 17/11/2026."
          },
          "untested": null,
          "warn": null
        },
        "sub": "Read this before you switch it on",
        "ticked": 0,
        "title": "Custom address",
        "top": null,
        "window": "KeyXtend dictation settings"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "cloud": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Back",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Close",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "facts",
            "kind": "service",
            "label": "Facts",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "lines",
            "kind": "service",
            "label": "Key and model",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "remove",
            "kind": "service",
            "label": "Remove key",
            "on": false,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "off",
            "kind": "service",
            "label": "Switch off",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "on",
            "kind": "service",
            "label": "Switch on",
            "on": false,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "line": null,
        "note": null,
        "page": "cloud",
        "pages": {
          "at": 1,
          "count": 6
        },
        "sheet": {
          "is": "cloud",
          "off": null,
          "rows": [
            {
              "line": "An HTTPS address, a model and a key you type",
              "marks": [
                {
                  "id": "off",
                  "text": "Off"
                }
              ],
              "name": "Custom address",
              "tag": null,
              "tick": false
            }
          ],
          "switch": {
            "kind": "cloud",
            "label": "Use cloud services",
            "on": true,
            "value": "On"
          }
        },
        "sub": "Your own key · no sound leaves before a dictation ends",
        "ticked": 0,
        "title": "Cloud services",
        "top": null,
        "window": "KeyXtend dictation settings"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "compare": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Back",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Close",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "summary",
            "kind": "button",
            "label": "Summary",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "",
            "kind": "compare",
            "label": "Start reading",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "line": "Ticked models: 2 of 2 · Processor",
        "note": null,
        "page": "compare",
        "pages": {
          "at": 0,
          "count": 1
        },
        "sheet": {
          "fetch": "To compare a model on this PC, download it first on the Models page.",
          "find": {
            "aimed": false,
            "caret": 0,
            "chip": 0,
            "chips": [
              {
                "arg": 0,
                "id": "",
                "kind": "chip",
                "label": "All",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 1,
                "id": "",
                "kind": "chip",
                "label": "This PC",
                "on": true,
                "tone": "plain"
              }
            ],
            "hint": "Search models",
            "id": "find",
            "name": "Where the model runs",
            "none": null,
            "said": {
              "arabic": false,
              "rtl": false,
              "text": ""
            }
          },
          "intro": "Read this text aloud once. Each ticked model then writes it, one after another.",
          "is": "ready",
          "list": "Texts to read",
          "pick": 0,
          "picks": [
            {
              "name": "Cohere Transcribe 2.0 Nano",
              "said": "Cohere Transcribe 2.0 Nano",
              "service": "",
              "tick": true
            },
            {
              "name": "Parakeet TDT 0.6b v3",
              "said": "Parakeet TDT 0.6b v3",
              "service": "",
              "tick": true
            }
          ],
          "send": null,
          "text": "The evening train leaves at a quarter past seven. Please bring a warm coat, two sandwiches and the blue umbrella, because the weather on the coast changes quickly.",
          "texts": [
            {
              "arg": 0,
              "id": "",
              "kind": "text",
              "label": "Everyday",
              "on": true,
              "tone": "plain"
            },
            {
              "arg": 1,
              "id": "",
              "kind": "text",
              "label": "Names and places",
              "on": true,
              "tone": "plain"
            },
            {
              "arg": 2,
              "id": "",
              "kind": "text",
              "label": "Numbers",
              "on": true,
              "tone": "plain"
            },
            {
              "arg": 3,
              "id": "",
              "kind": "text",
              "label": "A question",
              "on": true,
              "tone": "plain"
            },
            {
              "arg": 4,
              "id": "",
              "kind": "text",
              "label": "Technical words",
              "on": true,
              "tone": "plain"
            }
          ]
        },
        "sub": "For English",
        "ticked": 2,
        "title": "Compare models",
        "top": null,
        "window": "KeyXtend dictation settings"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "device": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Back",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Close",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "check",
            "kind": "button",
            "label": "Check",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "use",
            "kind": "button",
            "label": "Use",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "line": null,
        "note": null,
        "page": "device",
        "pages": {
          "at": 0,
          "count": 1
        },
        "sheet": {
          "is": "device",
          "rows": [
            {
              "check": null,
              "kind": "auto",
              "line": "The processor until a card passes its check",
              "mark": {
                "id": "used",
                "text": "In use"
              },
              "name": "Automatic",
              "tick": false,
              "used": true
            },
            {
              "check": null,
              "kind": "cpu",
              "line": "6 cores · 32 GB memory, 16 GB free",
              "mark": null,
              "name": "Processor",
              "tick": false,
              "used": false
            },
            {
              "check": null,
              "kind": "card",
              "line": "Graphics card · 8 GB, 4 GB free",
              "mark": {
                "id": "passed",
                "text": "Passed · 6× faster"
              },
              "name": "Graphics card, 8 GB",
              "tick": true,
              "used": false
            }
          ]
        },
        "sub": "Cards are checked before use",
        "ticked": 1,
        "title": "Device",
        "top": null,
        "window": "KeyXtend dictation settings"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "file": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Back",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Close",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "delete",
            "kind": "button",
            "label": "Delete file",
            "on": true,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "button",
            "label": "Download",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "use",
            "kind": "button",
            "label": "Use for this language",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "line": null,
        "note": null,
        "page": "models",
        "pages": {
          "at": 1,
          "count": 3
        },
        "sheet": {
          "band": null,
          "find": {
            "aimed": false,
            "caret": 0,
            "chip": 1,
            "chips": [
              {
                "arg": 0,
                "id": "",
                "kind": "chip",
                "label": "All",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 1,
                "id": "",
                "kind": "chip",
                "label": "This PC",
                "on": true,
                "tone": "plain"
              }
            ],
            "hint": "Search models",
            "id": "find",
            "name": "Where the model runs",
            "none": null,
            "said": {
              "arabic": false,
              "rtl": false,
              "text": ""
            }
          },
          "is": "models",
          "room": {
            "buttons": [
              {
                "arg": 0,
                "id": "change",
                "kind": "button",
                "label": "Change",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "open",
                "kind": "button",
                "label": "Open",
                "on": true,
                "tone": "plain"
              }
            ],
            "parts": [
              {
                "own": false,
                "text": "Models folder: "
              },
              {
                "own": true,
                "text": "D:\\KeyXtend\\models"
              },
              {
                "own": false,
                "text": " · 537 GB free"
              }
            ],
            "text": "Models folder: D:\\KeyXtend\\models · 537 GB free"
          },
          "rows": [
            {
              "fetch": null,
              "line": "620 MB",
              "marks": [
                {
                  "id": "used",
                  "text": "In use"
                }
              ],
              "name": "Whisper Large v3 Turbo",
              "tick": false
            },
            {
              "fetch": null,
              "line": "1.16 GB",
              "marks": [
                {
                  "id": "ready",
                  "text": "Ready"
                }
              ],
              "name": "Whisper Large v3",
              "tick": true
            },
            {
              "fetch": null,
              "line": "2.19 GB",
              "marks": [
                {
                  "id": "download",
                  "text": "Not downloaded"
                }
              ],
              "name": "Qwen3-ASR 1.7B",
              "tick": false
            },
            {
              "fetch": null,
              "line": "1.14 GB",
              "marks": [
                {
                  "id": "download",
                  "text": "Not downloaded"
                }
              ],
              "name": "Canary 1b v2",
              "tick": false
            }
          ],
          "slow": null,
          "untested": null
        },
        "sub": "For English",
        "ticked": 1,
        "title": "Models",
        "top": {
          "id": "best",
          "name": "Cohere Transcribe 2.0 Nano",
          "text": "Recommended for English:"
        },
        "window": "KeyXtend dictation settings"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "history": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Back",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Close",
          "on": true,
          "tone": "plain"
        },
        "extra": {
          "arg": 0,
          "id": "delete-all",
          "kind": "button",
          "label": "Delete all",
          "on": true,
          "tone": "plain"
        },
        "foot": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "button",
            "label": "Copy",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "pin",
            "kind": "button",
            "label": "Pin",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "delete",
            "kind": "button",
            "label": "Delete",
            "on": true,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "insert",
            "kind": "button",
            "label": "Insert",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "line": null,
        "note": null,
        "page": "history",
        "pages": {
          "at": 0,
          "count": 1
        },
        "sheet": {
          "empty": null,
          "is": "history",
          "rows": [
            {
              "arabic": false,
              "id": 1,
              "meta": "Today 10:42 · English · Cohere Transcribe 2.0 Nano",
              "name": "Please bring bread and milk., Today 10:42 · English · Cohere Transcribe 2.0 Nano",
              "pinned": false,
              "rtl": false,
              "text": "Please bring bread and milk.",
              "tick": null
            },
            {
              "arabic": false,
              "id": 0,
              "meta": "Today 10:41 · English · Cohere Transcribe 2.0 Nano",
              "name": "Lunch is at noon on Friday., Today 10:41 · English · Cohere Transcribe 2.0 Nano, Ticked 1",
              "pinned": false,
              "rtl": false,
              "text": "Lunch is at noon on Friday.",
              "tick": 1
            }
          ],
          "unpin": false
        },
        "sub": "2 texts · newest first",
        "ticked": 1,
        "title": "History",
        "top": null,
        "window": "KeyXtend dictation settings"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "home": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": null,
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Close",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "again",
            "kind": "button",
            "label": "Try again",
            "on": false,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "line": "Transcribes the last recording again with the choices here.",
        "note": null,
        "page": "home",
        "pages": {
          "at": 0,
          "count": 2
        },
        "sheet": {
          "is": "home",
          "rows": [
            {
              "label": "Models",
              "tab": "models",
              "value": "Cohere Transcribe 2.0 Nano"
            },
            {
              "label": "Cloud services",
              "tab": "cloud",
              "value": "Off"
            },
            {
              "label": "Device",
              "tab": "device",
              "value": "Automatic (processor)"
            },
            {
              "label": "Compare models",
              "tab": "compare",
              "value": "Not run yet"
            },
            {
              "label": "History",
              "tab": "history",
              "value": "0 texts"
            }
          ]
        },
        "sub": "Language: English",
        "ticked": 0,
        "title": "Dictation",
        "top": null,
        "window": "KeyXtend dictation settings"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "key": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Back",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Close",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "facts",
            "kind": "service",
            "label": "Facts",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "remove",
            "kind": "service",
            "label": "Remove key",
            "on": true,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "off",
            "kind": "service",
            "label": "Switch off",
            "on": true,
            "tone": "plain"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "line": "The key is kept encrypted on this PC and never shown.",
        "note": null,
        "page": "service",
        "pages": {
          "at": 0,
          "count": 1
        },
        "sheet": {
          "address": {
            "at": 0,
            "buttons": [
              {
                "arg": 0,
                "id": "address",
                "kind": "paste",
                "label": "Paste",
                "name": "Paste the address",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "address",
                "kind": "save",
                "label": "Save",
                "name": "Save the address",
                "on": false,
                "tone": "plain"
              }
            ],
            "caption": "Address",
            "dots": 0,
            "fault": null,
            "hint": "Your service’s address, such as https://example.com/v1/audio/transcriptions",
            "id": "address",
            "mask": null,
            "text": "",
            "typed": 0,
            "typing": true
          },
          "check": {
            "id": "no-test",
            "text": "No test call here: the first dictation tests the key.",
            "warns": false,
            "works": false
          },
          "is": "service",
          "keep": null,
          "key": {
            "at": 0,
            "buttons": [
              {
                "arg": 0,
                "id": "key",
                "kind": "paste",
                "label": "Paste",
                "name": "Paste the key",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "key",
                "kind": "save",
                "label": "Save",
                "name": "Save the key",
                "on": false,
                "tone": "plain"
              }
            ],
            "caption": "Key",
            "dots": 24,
            "fault": null,
            "hint": "Type or paste your key",
            "id": "key",
            "mask": "••••••••",
            "text": "",
            "typed": 0,
            "typing": false
          },
          "link": null,
          "model": {
            "at": 0,
            "buttons": [
              {
                "arg": 0,
                "id": "model",
                "kind": "paste",
                "label": "Paste",
                "name": "Paste the model",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "model",
                "kind": "save",
                "label": "Save",
                "name": "Save the model",
                "on": false,
                "tone": "plain"
              }
            ],
            "caption": "Other model",
            "dots": 0,
            "fault": null,
            "hint": "A model id from the service’s page",
            "id": "model",
            "mask": null,
            "text": "",
            "typed": 0,
            "typing": false
          },
          "order": [
            "address",
            "model",
            "key"
          ]
        },
        "sub": "Needs an address",
        "ticked": 0,
        "title": "Custom address",
        "top": null,
        "window": "KeyXtend dictation settings"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "listens": {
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
        "elapsedMs": 7000,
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
        "name": "Cohere Nano",
        "said": "Cohere Nano writes what you say"
      },
      "panel": null,
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "models": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Back",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Close",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "delete",
            "kind": "button",
            "label": "Delete file",
            "on": false,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "button",
            "label": "Download",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "use",
            "kind": "button",
            "label": "Use for this language",
            "on": false,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "line": null,
        "note": null,
        "page": "models",
        "pages": {
          "at": 1,
          "count": 3
        },
        "sheet": {
          "band": null,
          "find": {
            "aimed": false,
            "caret": 0,
            "chip": 1,
            "chips": [
              {
                "arg": 0,
                "id": "",
                "kind": "chip",
                "label": "All",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 1,
                "id": "",
                "kind": "chip",
                "label": "This PC",
                "on": true,
                "tone": "plain"
              }
            ],
            "hint": "Search models",
            "id": "find",
            "name": "Where the model runs",
            "none": null,
            "said": {
              "arabic": false,
              "rtl": false,
              "text": ""
            }
          },
          "is": "models",
          "room": {
            "buttons": [
              {
                "arg": 0,
                "id": "change",
                "kind": "button",
                "label": "Change",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "open",
                "kind": "button",
                "label": "Open",
                "on": true,
                "tone": "plain"
              }
            ],
            "parts": [
              {
                "own": false,
                "text": "Models folder: "
              },
              {
                "own": true,
                "text": "D:\\KeyXtend\\models"
              },
              {
                "own": false,
                "text": " · 537 GB free"
              }
            ],
            "text": "Models folder: D:\\KeyXtend\\models · 537 GB free"
          },
          "rows": [
            {
              "fetch": null,
              "line": "620 MB",
              "marks": [
                {
                  "id": "used",
                  "text": "In use"
                }
              ],
              "name": "Whisper Large v3 Turbo",
              "tick": false
            },
            {
              "fetch": null,
              "line": "1.16 GB",
              "marks": [
                {
                  "id": "download",
                  "text": "Not downloaded"
                }
              ],
              "name": "Whisper Large v3",
              "tick": true
            },
            {
              "fetch": null,
              "line": "2.19 GB",
              "marks": [
                {
                  "id": "download",
                  "text": "Not downloaded"
                }
              ],
              "name": "Qwen3-ASR 1.7B",
              "tick": false
            },
            {
              "fetch": null,
              "line": "1.14 GB",
              "marks": [
                {
                  "id": "download",
                  "text": "Not downloaded"
                }
              ],
              "name": "Canary 1b v2",
              "tick": false
            }
          ],
          "slow": null,
          "untested": null
        },
        "sub": "For English",
        "ticked": 1,
        "title": "Models",
        "top": {
          "id": "best",
          "name": "Cohere Transcribe 2.0 Nano",
          "text": "Recommended for English:"
        },
        "window": "KeyXtend dictation settings"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "no-model": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "Download · 528 MB",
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
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "options": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Back",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Close",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [],
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "line": "Changes apply at once.",
        "note": null,
        "page": "options",
        "pages": {
          "at": 0,
          "count": 5
        },
        "sheet": {
          "is": "options",
          "rows": [
            {
              "chips": null,
              "key": "sounds",
              "kind": "switch",
              "label": "Start and stop sounds",
              "live": true,
              "on": true,
              "steps": null,
              "value": "On"
            },
            {
              "chips": null,
              "key": "silence_stop",
              "kind": "switch",
              "label": "Stop after silence",
              "live": true,
              "on": true,
              "steps": null,
              "value": "On"
            },
            {
              "chips": null,
              "key": "silence_stop_s",
              "kind": "number",
              "label": "Silence before stopping",
              "live": true,
              "on": false,
              "steps": {
                "high": false,
                "low": false,
                "minus": "Less: Silence before stopping",
                "plus": "More: Silence before stopping"
              },
              "value": "3 s"
            },
            {
              "chips": null,
              "key": "done_ms",
              "kind": "number",
              "label": "Text stays on the bar",
              "live": true,
              "on": false,
              "steps": {
                "high": false,
                "low": false,
                "minus": "Less: Text stays on the bar",
                "plus": "More: Text stays on the bar"
              },
              "value": "9 s"
            },
            {
              "chips": null,
              "key": "place",
              "kind": "choice",
              "label": "Bar position",
              "live": true,
              "on": false,
              "steps": {
                "high": false,
                "low": true,
                "minus": "Less: Bar position",
                "plus": "More: Bar position"
              },
              "value": "Above the keyboard"
            }
          ]
        },
        "sub": "For every language",
        "ticked": 0,
        "title": "Options",
        "top": null,
        "window": "KeyXtend dictation settings"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "service": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Back",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Close",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "facts",
            "kind": "service",
            "label": "Facts",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "lines",
            "kind": "service",
            "label": "Key and model",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "remove",
            "kind": "service",
            "label": "Remove key",
            "on": false,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "off",
            "kind": "service",
            "label": "Switch off",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "on",
            "kind": "service",
            "label": "Switch on",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "English",
          "rtl": false
        },
        "line": null,
        "note": null,
        "page": "cloud",
        "pages": {
          "at": 0,
          "count": 3
        },
        "sheet": {
          "is": "cloud",
          "off": null,
          "rows": [
            {
              "line": "Free: 2 hours or 100 requests a day, whichever comes first",
              "marks": [
                {
                  "id": "off",
                  "text": "Off"
                }
              ],
              "name": "Groq",
              "tag": null,
              "tick": false
            },
            {
              "line": "An HTTPS address, a model and a key you type",
              "marks": [
                {
                  "id": "off",
                  "text": "Off"
                }
              ],
              "name": "Custom address",
              "tag": null,
              "tick": true
            }
          ],
          "switch": {
            "kind": "cloud",
            "label": "Use cloud services",
            "on": true,
            "value": "On"
          }
        },
        "sub": "Your own key · no sound leaves before a dictation ends",
        "ticked": 1,
        "title": "Cloud services",
        "top": null,
        "window": "KeyXtend dictation settings"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copied",
        "gear": "Dictation settings",
        "timer": "%1:%2",
        "title": "Dictation",
        "window": "KeyXtend dictation bar"
      }
    },
    "typed": {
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
          "text": "Lunch is at noon on Friday."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 0,
      "sounds": false,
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
    "ask": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Retour",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Fermer",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 1,
            "id": "",
            "kind": "confirm",
            "label": "Oui",
            "on": true,
            "tone": "primary"
          },
          {
            "arg": 0,
            "id": "",
            "kind": "confirm",
            "label": "Non",
            "on": true,
            "tone": "plain"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "line": "Garder les modèles ici ? 537 Go libres. D:\\KeyXtend\\models",
        "note": null,
        "page": "models",
        "pages": {
          "at": 0,
          "count": 3
        },
        "parts": [
          {
            "own": false,
            "text": "Garder les modèles ici ? 537 Go libres. "
          },
          {
            "own": true,
            "text": "D:\\KeyXtend\\models"
          }
        ],
        "sheet": {
          "band": null,
          "find": {
            "aimed": false,
            "caret": 0,
            "chip": 1,
            "chips": [
              {
                "arg": 0,
                "id": "",
                "kind": "chip",
                "label": "Tous",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 1,
                "id": "",
                "kind": "chip",
                "label": "Ce PC",
                "on": true,
                "tone": "plain"
              }
            ],
            "hint": "Rechercher un modèle",
            "id": "find",
            "name": "Où le modèle s’exécute",
            "none": null,
            "said": {
              "arabic": false,
              "rtl": false,
              "text": ""
            }
          },
          "is": "models",
          "room": null,
          "rows": [
            {
              "fetch": null,
              "line": "740 Mo",
              "marks": [
                {
                  "id": "default",
                  "text": "Par défaut"
                },
                {
                  "id": "download",
                  "text": "Non téléchargé"
                }
              ],
              "name": "Parakeet TDT 0.6b v3",
              "tick": true
            },
            {
              "fetch": null,
              "line": "2,35 Go",
              "marks": [
                {
                  "id": "download",
                  "text": "Non téléchargé"
                }
              ],
              "name": "Cohere Transcribe 2.0",
              "tick": false
            },
            {
              "fetch": null,
              "line": "528 Mo",
              "marks": [
                {
                  "id": "download",
                  "text": "Non téléchargé"
                }
              ],
              "name": "Cohere Transcribe 2.0 Nano",
              "tick": false
            },
            {
              "fetch": null,
              "line": "620 Mo",
              "marks": [
                {
                  "id": "download",
                  "text": "Non téléchargé"
                }
              ],
              "name": "Whisper Large v3 Turbo",
              "tick": false
            }
          ],
          "slow": null,
          "untested": null
        },
        "sub": "En français",
        "ticked": 1,
        "title": "Modèles",
        "top": {
          "id": "best",
          "name": "Parakeet TDT 0.6b v3",
          "text": "Conseillé en français :"
        },
        "window": "Réglages de la dictée de KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "card": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Retour",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Fermer",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "",
            "kind": "confirm",
            "label": "Annuler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 1,
            "id": "",
            "kind": "confirm",
            "label": "Confirmer",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "line": "Votre voix part vers l’adresse que vous saisissez à la fin de la dictée, avec votre propre clé, la langue et le nom du modèle ; rien ne part pendant que vous parlez. La dictée se termine à votre clic, à sa durée maximale, ou après un silence si vous l’avez choisi.",
        "note": null,
        "page": "card",
        "pages": {
          "at": 1,
          "count": 2
        },
        "sheet": {
          "facts": [
            {
              "id": "free",
              "label": "Quota gratuit",
              "said": "Quota gratuit, Inconnu ; cela dépend du service",
              "value": {
                "parts": [
                  {
                    "own": false,
                    "text": "Inconnu ; cela dépend du service"
                  }
                ],
                "text": "Inconnu ; cela dépend du service"
              },
              "warn": false
            },
            {
              "id": "light",
              "label": "Usage léger · 15 heures par mois",
              "said": "Usage léger · 15 heures par mois, Inconnu ; cela dépend du service",
              "value": {
                "parts": [
                  {
                    "own": false,
                    "text": "Inconnu ; cela dépend du service"
                  }
                ],
                "text": "Inconnu ; cela dépend du service"
              },
              "warn": false
            },
            {
              "id": "heavy",
              "label": "Usage intensif · 60 heures par mois",
              "said": "Usage intensif · 60 heures par mois, Inconnu ; cela dépend du service",
              "value": {
                "parts": [
                  {
                    "own": false,
                    "text": "Inconnu ; cela dépend du service"
                  }
                ],
                "text": "Inconnu ; cela dépend du service"
              },
              "warn": false
            }
          ],
          "is": "card",
          "read": {
            "link": null,
            "old": null,
            "said": "Informations relevées le 17/11/2026.",
            "text": "Informations relevées le 17/11/2026."
          },
          "untested": null,
          "warn": null
        },
        "sub": "À lire avant d’activer",
        "ticked": 0,
        "title": "Adresse personnalisée",
        "top": null,
        "window": "Réglages de la dictée de KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "cloud": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Retour",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Fermer",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "facts",
            "kind": "service",
            "label": "Informations",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "lines",
            "kind": "service",
            "label": "Clé et modèle",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "remove",
            "kind": "service",
            "label": "Retirer la clé",
            "on": false,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "off",
            "kind": "service",
            "label": "Désactiver",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "on",
            "kind": "service",
            "label": "Activer",
            "on": false,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "line": null,
        "note": null,
        "page": "cloud",
        "pages": {
          "at": 1,
          "count": 6
        },
        "sheet": {
          "is": "cloud",
          "off": null,
          "rows": [
            {
              "line": "Une adresse HTTPS, un modèle et une clé à saisir",
              "marks": [
                {
                  "id": "off",
                  "text": "Désactivé"
                }
              ],
              "name": "Adresse personnalisée",
              "tag": null,
              "tick": false
            }
          ],
          "switch": {
            "kind": "cloud",
            "label": "Utiliser les services cloud",
            "on": true,
            "value": "Activé"
          }
        },
        "sub": "Votre propre clé · aucun son ne part avant la fin de la dictée",
        "ticked": 0,
        "title": "Services cloud",
        "top": null,
        "window": "Réglages de la dictée de KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "compare": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Retour",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Fermer",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "summary",
            "kind": "button",
            "label": "Résumé",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "",
            "kind": "compare",
            "label": "Commencer la lecture",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "line": "Modèles cochés : 2 sur 2 · Processeur",
        "note": null,
        "page": "compare",
        "pages": {
          "at": 0,
          "count": 1
        },
        "sheet": {
          "fetch": "Pour comparer un modèle sur ce PC, téléchargez-le d’abord sur la page Modèles.",
          "find": {
            "aimed": false,
            "caret": 0,
            "chip": 0,
            "chips": [
              {
                "arg": 0,
                "id": "",
                "kind": "chip",
                "label": "Tous",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 1,
                "id": "",
                "kind": "chip",
                "label": "Ce PC",
                "on": true,
                "tone": "plain"
              }
            ],
            "hint": "Rechercher un modèle",
            "id": "find",
            "name": "Où le modèle s’exécute",
            "none": null,
            "said": {
              "arabic": false,
              "rtl": false,
              "text": ""
            }
          },
          "intro": "Lisez ce texte à voix haute une fois. Chaque modèle coché l’écrit ensuite, l’un après l’autre.",
          "is": "ready",
          "list": "Textes à lire",
          "pick": 0,
          "picks": [
            {
              "name": "Cohere Transcribe 2.0 Nano",
              "said": "Cohere Transcribe 2.0 Nano",
              "service": "",
              "tick": true
            },
            {
              "name": "Whisper Large v3 Turbo",
              "said": "Whisper Large v3 Turbo",
              "service": "",
              "tick": true
            }
          ],
          "send": null,
          "text": "Le train du soir part à sept heures et quart. Prenez un manteau chaud, deux sandwichs et le parapluie bleu, car le temps change vite sur la côte.",
          "texts": [
            {
              "arg": 0,
              "id": "",
              "kind": "text",
              "label": "Quotidien",
              "on": true,
              "tone": "plain"
            },
            {
              "arg": 1,
              "id": "",
              "kind": "text",
              "label": "Noms et lieux",
              "on": true,
              "tone": "plain"
            },
            {
              "arg": 2,
              "id": "",
              "kind": "text",
              "label": "Nombres",
              "on": true,
              "tone": "plain"
            },
            {
              "arg": 3,
              "id": "",
              "kind": "text",
              "label": "Une question",
              "on": true,
              "tone": "plain"
            },
            {
              "arg": 4,
              "id": "",
              "kind": "text",
              "label": "Mots techniques",
              "on": true,
              "tone": "plain"
            }
          ]
        },
        "sub": "En français",
        "ticked": 2,
        "title": "Comparer les modèles",
        "top": null,
        "window": "Réglages de la dictée de KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "device": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Retour",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Fermer",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "check",
            "kind": "button",
            "label": "Tester",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "use",
            "kind": "button",
            "label": "Utiliser",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "line": null,
        "note": null,
        "page": "device",
        "pages": {
          "at": 0,
          "count": 1
        },
        "sheet": {
          "is": "device",
          "rows": [
            {
              "check": null,
              "kind": "auto",
              "line": "Le processeur tant qu’aucune carte n’a réussi son test",
              "mark": {
                "id": "used",
                "text": "Utilisé"
              },
              "name": "Automatique",
              "tick": false,
              "used": true
            },
            {
              "check": null,
              "kind": "cpu",
              "line": "6 cœurs · 32 Go de mémoire, 16 Go libres",
              "mark": null,
              "name": "Processeur",
              "tick": false,
              "used": false
            },
            {
              "check": null,
              "kind": "card",
              "line": "Carte graphique · 8 Go, 4 Go libres",
              "mark": {
                "id": "passed",
                "text": "Réussi · 6× plus rapide"
              },
              "name": "Carte graphique, 8 Go",
              "tick": true,
              "used": false
            }
          ]
        },
        "sub": "Les cartes sont testées avant usage",
        "ticked": 1,
        "title": "Unité de calcul",
        "top": null,
        "window": "Réglages de la dictée de KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "file": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Retour",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Fermer",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "delete",
            "kind": "button",
            "label": "Supprimer le fichier",
            "on": true,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "button",
            "label": "Télécharger",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "use",
            "kind": "button",
            "label": "Utiliser pour cette langue",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "line": null,
        "note": null,
        "page": "models",
        "pages": {
          "at": 1,
          "count": 3
        },
        "sheet": {
          "band": null,
          "find": {
            "aimed": false,
            "caret": 0,
            "chip": 1,
            "chips": [
              {
                "arg": 0,
                "id": "",
                "kind": "chip",
                "label": "Tous",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 1,
                "id": "",
                "kind": "chip",
                "label": "Ce PC",
                "on": true,
                "tone": "plain"
              }
            ],
            "hint": "Rechercher un modèle",
            "id": "find",
            "name": "Où le modèle s’exécute",
            "none": null,
            "said": {
              "arabic": false,
              "rtl": false,
              "text": ""
            }
          },
          "is": "models",
          "room": {
            "buttons": [
              {
                "arg": 0,
                "id": "change",
                "kind": "button",
                "label": "Changer",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "open",
                "kind": "button",
                "label": "Ouvrir",
                "on": true,
                "tone": "plain"
              }
            ],
            "parts": [
              {
                "own": false,
                "text": "Dossier des modèles : "
              },
              {
                "own": true,
                "text": "D:\\KeyXtend\\models"
              },
              {
                "own": false,
                "text": " · 537 Go libres"
              }
            ],
            "text": "Dossier des modèles : D:\\KeyXtend\\models · 537 Go libres"
          },
          "rows": [
            {
              "fetch": null,
              "line": "1,14 Go",
              "marks": [
                {
                  "id": "used",
                  "text": "Utilisé"
                }
              ],
              "name": "Canary 1b v2",
              "tick": false
            },
            {
              "fetch": null,
              "line": "1,16 Go",
              "marks": [
                {
                  "id": "ready",
                  "text": "Prêt"
                }
              ],
              "name": "Whisper Large v3",
              "tick": true
            },
            {
              "fetch": null,
              "line": "850 Mo",
              "marks": [
                {
                  "id": "download",
                  "text": "Non téléchargé"
                }
              ],
              "name": "Qwen3-ASR 0.6B",
              "tick": false
            },
            {
              "fetch": null,
              "line": "557 Mo",
              "marks": [
                {
                  "id": "download",
                  "text": "Non téléchargé"
                }
              ],
              "name": "Rumble 2 Flash",
              "tick": false
            }
          ],
          "slow": null,
          "untested": null
        },
        "sub": "En français",
        "ticked": 1,
        "title": "Modèles",
        "top": {
          "id": "best",
          "name": "Parakeet TDT 0.6b v3",
          "text": "Conseillé en français :"
        },
        "window": "Réglages de la dictée de KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "history": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Retour",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Fermer",
          "on": true,
          "tone": "plain"
        },
        "extra": {
          "arg": 0,
          "id": "delete-all",
          "kind": "button",
          "label": "Tout supprimer",
          "on": true,
          "tone": "plain"
        },
        "foot": [
          {
            "arg": 0,
            "id": "copy",
            "kind": "button",
            "label": "Copier",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "pin",
            "kind": "button",
            "label": "Épingler",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "delete",
            "kind": "button",
            "label": "Supprimer",
            "on": true,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "insert",
            "kind": "button",
            "label": "Insérer",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "line": null,
        "note": null,
        "page": "history",
        "pages": {
          "at": 0,
          "count": 1
        },
        "sheet": {
          "empty": null,
          "is": "history",
          "rows": [
            {
              "arabic": false,
              "id": 1,
              "meta": "Aujourd’hui 10:42 · Français · Parakeet TDT 0.6b v3",
              "name": "Merci d’apporter du pain et du lait., Aujourd’hui 10:42 · Français · Parakeet TDT 0.6b v3",
              "pinned": false,
              "rtl": false,
              "text": "Merci d’apporter du pain et du lait.",
              "tick": null
            },
            {
              "arabic": false,
              "id": 0,
              "meta": "Aujourd’hui 10:41 · Français · Parakeet TDT 0.6b v3",
              "name": "Le repas est vendredi à midi., Aujourd’hui 10:41 · Français · Parakeet TDT 0.6b v3, Coché 1",
              "pinned": false,
              "rtl": false,
              "text": "Le repas est vendredi à midi.",
              "tick": 1
            }
          ],
          "unpin": false
        },
        "sub": "2 textes · les plus récents d’abord",
        "ticked": 1,
        "title": "Historique",
        "top": null,
        "window": "Réglages de la dictée de KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "home": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": null,
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Fermer",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "again",
            "kind": "button",
            "label": "Réessayer",
            "on": false,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "line": "Retranscrit le dernier enregistrement avec les choix faits ici.",
        "note": null,
        "page": "home",
        "pages": {
          "at": 0,
          "count": 2
        },
        "sheet": {
          "is": "home",
          "rows": [
            {
              "label": "Modèles",
              "tab": "models",
              "value": "Parakeet TDT 0.6b v3"
            },
            {
              "label": "Services cloud",
              "tab": "cloud",
              "value": "Désactivé"
            },
            {
              "label": "Unité de calcul",
              "tab": "device",
              "value": "Automatique (processeur)"
            },
            {
              "label": "Comparer les modèles",
              "tab": "compare",
              "value": "Aucune comparaison pour l’instant"
            },
            {
              "label": "Historique",
              "tab": "history",
              "value": "0 texte"
            }
          ]
        },
        "sub": "Langue : français",
        "ticked": 0,
        "title": "Dictée",
        "top": null,
        "window": "Réglages de la dictée de KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "key": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Retour",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Fermer",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "facts",
            "kind": "service",
            "label": "Informations",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "remove",
            "kind": "service",
            "label": "Retirer la clé",
            "on": true,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "off",
            "kind": "service",
            "label": "Désactiver",
            "on": true,
            "tone": "plain"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "line": "La clé est chiffrée sur ce PC et jamais affichée.",
        "note": null,
        "page": "service",
        "pages": {
          "at": 0,
          "count": 1
        },
        "sheet": {
          "address": {
            "at": 0,
            "buttons": [
              {
                "arg": 0,
                "id": "address",
                "kind": "paste",
                "label": "Coller",
                "name": "Coller l’adresse",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "address",
                "kind": "save",
                "label": "Enregistrer",
                "name": "Enregistrer l’adresse",
                "on": false,
                "tone": "plain"
              }
            ],
            "caption": "Adresse",
            "dots": 0,
            "fault": null,
            "hint": "L’adresse de votre service, par exemple https://example.com/v1/audio/transcriptions",
            "id": "address",
            "mask": null,
            "text": "",
            "typed": 0,
            "typing": true
          },
          "check": {
            "id": "no-test",
            "text": "Pas de test possible ici : la première dictée testera la clé.",
            "warns": false,
            "works": false
          },
          "is": "service",
          "keep": null,
          "key": {
            "at": 0,
            "buttons": [
              {
                "arg": 0,
                "id": "key",
                "kind": "paste",
                "label": "Coller",
                "name": "Coller la clé",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "key",
                "kind": "save",
                "label": "Enregistrer",
                "name": "Enregistrer la clé",
                "on": false,
                "tone": "plain"
              }
            ],
            "caption": "Clé",
            "dots": 24,
            "fault": null,
            "hint": "Tapez ou collez votre clé",
            "id": "key",
            "mask": "••••••••",
            "text": "",
            "typed": 0,
            "typing": false
          },
          "link": null,
          "model": {
            "at": 0,
            "buttons": [
              {
                "arg": 0,
                "id": "model",
                "kind": "paste",
                "label": "Coller",
                "name": "Coller le modèle",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "model",
                "kind": "save",
                "label": "Enregistrer",
                "name": "Enregistrer le modèle",
                "on": false,
                "tone": "plain"
              }
            ],
            "caption": "Autre modèle",
            "dots": 0,
            "fault": null,
            "hint": "L’identifiant du modèle, sur la page du service",
            "id": "model",
            "mask": null,
            "text": "",
            "typed": 0,
            "typing": false
          },
          "order": [
            "address",
            "model",
            "key"
          ]
        },
        "sub": "Adresse requise",
        "ticked": 0,
        "title": "Adresse personnalisée",
        "top": null,
        "window": "Réglages de la dictée de KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "listens": {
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
        "elapsedMs": 7000,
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
        "name": "Parakeet",
        "said": "Parakeet transcrit ce que vous dites"
      },
      "panel": null,
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "models": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Retour",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Fermer",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "delete",
            "kind": "button",
            "label": "Supprimer le fichier",
            "on": false,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "download",
            "kind": "button",
            "label": "Télécharger",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "use",
            "kind": "button",
            "label": "Utiliser pour cette langue",
            "on": false,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "line": null,
        "note": null,
        "page": "models",
        "pages": {
          "at": 1,
          "count": 3
        },
        "sheet": {
          "band": null,
          "find": {
            "aimed": false,
            "caret": 0,
            "chip": 1,
            "chips": [
              {
                "arg": 0,
                "id": "",
                "kind": "chip",
                "label": "Tous",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 1,
                "id": "",
                "kind": "chip",
                "label": "Ce PC",
                "on": true,
                "tone": "plain"
              }
            ],
            "hint": "Rechercher un modèle",
            "id": "find",
            "name": "Où le modèle s’exécute",
            "none": null,
            "said": {
              "arabic": false,
              "rtl": false,
              "text": ""
            }
          },
          "is": "models",
          "room": {
            "buttons": [
              {
                "arg": 0,
                "id": "change",
                "kind": "button",
                "label": "Changer",
                "on": true,
                "tone": "plain"
              },
              {
                "arg": 0,
                "id": "open",
                "kind": "button",
                "label": "Ouvrir",
                "on": true,
                "tone": "plain"
              }
            ],
            "parts": [
              {
                "own": false,
                "text": "Dossier des modèles : "
              },
              {
                "own": true,
                "text": "D:\\KeyXtend\\models"
              },
              {
                "own": false,
                "text": " · 537 Go libres"
              }
            ],
            "text": "Dossier des modèles : D:\\KeyXtend\\models · 537 Go libres"
          },
          "rows": [
            {
              "fetch": null,
              "line": "1,14 Go",
              "marks": [
                {
                  "id": "used",
                  "text": "Utilisé"
                }
              ],
              "name": "Canary 1b v2",
              "tick": false
            },
            {
              "fetch": null,
              "line": "1,16 Go",
              "marks": [
                {
                  "id": "download",
                  "text": "Non téléchargé"
                }
              ],
              "name": "Whisper Large v3",
              "tick": true
            },
            {
              "fetch": null,
              "line": "850 Mo",
              "marks": [
                {
                  "id": "download",
                  "text": "Non téléchargé"
                }
              ],
              "name": "Qwen3-ASR 0.6B",
              "tick": false
            },
            {
              "fetch": null,
              "line": "557 Mo",
              "marks": [
                {
                  "id": "download",
                  "text": "Non téléchargé"
                }
              ],
              "name": "Rumble 2 Flash",
              "tick": false
            }
          ],
          "slow": null,
          "untested": null
        },
        "sub": "En français",
        "ticked": 1,
        "title": "Modèles",
        "top": {
          "id": "best",
          "name": "Parakeet TDT 0.6b v3",
          "text": "Conseillé en français :"
        },
        "window": "Réglages de la dictée de KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "no-model": {
      "bar": {
        "buttons": [
          {
            "arg": 0,
            "id": "download",
            "kind": "bar",
            "label": "Télécharger · 740 Mo",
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
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "options": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Retour",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Fermer",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [],
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "line": "Les changements s’appliquent tout de suite.",
        "note": null,
        "page": "options",
        "pages": {
          "at": 0,
          "count": 5
        },
        "sheet": {
          "is": "options",
          "rows": [
            {
              "chips": null,
              "key": "sounds",
              "kind": "switch",
              "label": "Sons de début et de fin",
              "live": true,
              "on": true,
              "steps": null,
              "value": "Activé"
            },
            {
              "chips": null,
              "key": "silence_stop",
              "kind": "switch",
              "label": "Arrêt après un silence",
              "live": true,
              "on": true,
              "steps": null,
              "value": "Activé"
            },
            {
              "chips": null,
              "key": "silence_stop_s",
              "kind": "number",
              "label": "Silence avant l’arrêt",
              "live": true,
              "on": false,
              "steps": {
                "high": false,
                "low": false,
                "minus": "Moins : Silence avant l’arrêt",
                "plus": "Plus : Silence avant l’arrêt"
              },
              "value": "3 s"
            },
            {
              "chips": null,
              "key": "done_ms",
              "kind": "number",
              "label": "Durée d’affichage du texte",
              "live": true,
              "on": false,
              "steps": {
                "high": false,
                "low": false,
                "minus": "Moins : Durée d’affichage du texte",
                "plus": "Plus : Durée d’affichage du texte"
              },
              "value": "9 s"
            },
            {
              "chips": null,
              "key": "place",
              "kind": "choice",
              "label": "Position de la barre",
              "live": true,
              "on": false,
              "steps": {
                "high": false,
                "low": true,
                "minus": "Moins : Position de la barre",
                "plus": "Plus : Position de la barre"
              },
              "value": "Au-dessus du clavier"
            }
          ]
        },
        "sub": "Pour toutes les langues",
        "ticked": 0,
        "title": "Options",
        "top": null,
        "window": "Réglages de la dictée de KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "service": {
      "bar": {
        "state": "hidden"
      },
      "mark": null,
      "panel": {
        "back": {
          "arg": 0,
          "id": "back",
          "kind": "button",
          "label": "Retour",
          "on": true,
          "tone": "plain"
        },
        "close": {
          "arg": 0,
          "id": "close",
          "kind": "button",
          "label": "Fermer",
          "on": true,
          "tone": "plain"
        },
        "extra": null,
        "foot": [
          {
            "arg": 0,
            "id": "facts",
            "kind": "service",
            "label": "Informations",
            "on": true,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "lines",
            "kind": "service",
            "label": "Clé et modèle",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "remove",
            "kind": "service",
            "label": "Retirer la clé",
            "on": false,
            "tone": "danger"
          },
          {
            "arg": 0,
            "id": "off",
            "kind": "service",
            "label": "Désactiver",
            "on": false,
            "tone": "plain"
          },
          {
            "arg": 0,
            "id": "on",
            "kind": "service",
            "label": "Activer",
            "on": true,
            "tone": "primary"
          }
        ],
        "lang": {
          "arabic": false,
          "name": "Français",
          "rtl": false
        },
        "line": null,
        "note": null,
        "page": "cloud",
        "pages": {
          "at": 0,
          "count": 3
        },
        "sheet": {
          "is": "cloud",
          "off": null,
          "rows": [
            {
              "line": "Gratuit : 2 heures ou 100 requêtes par jour, au premier des deux atteint",
              "marks": [
                {
                  "id": "off",
                  "text": "Désactivé"
                }
              ],
              "name": "Groq",
              "tag": null,
              "tick": false
            },
            {
              "line": "Une adresse HTTPS, un modèle et une clé à saisir",
              "marks": [
                {
                  "id": "off",
                  "text": "Désactivé"
                }
              ],
              "name": "Adresse personnalisée",
              "tag": null,
              "tick": true
            }
          ],
          "switch": {
            "kind": "cloud",
            "label": "Utiliser les services cloud",
            "on": true,
            "value": "Activé"
          }
        },
        "sub": "Votre propre clé · aucun son ne part avant la fin de la dictée",
        "ticked": 1,
        "title": "Services cloud",
        "top": null,
        "window": "Réglages de la dictée de KeyXtend"
      },
      "place": "above",
      "round": 0,
      "sounds": false,
      "words": {
        "copied": "Copié",
        "gear": "Réglages de la dictée",
        "timer": "%1:%2",
        "title": "Dictée",
        "window": "Barre de dictée de KeyXtend"
      }
    },
    "typed": {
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
          "text": "Le repas est vendredi à midi."
        }
      },
      "mark": null,
      "panel": null,
      "place": "above",
      "round": 0,
      "sounds": false,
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
