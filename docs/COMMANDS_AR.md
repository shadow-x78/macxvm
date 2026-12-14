<div align="center">

# الأوامر - MacXVM

[![الإصدار](https://img.shields.io/badge/version-1.2.5-2563eb?style=flat-square&logo=semver)](../CHANGELOG.md)
[![الرخصة](https://img.shields.io/badge/license-Apache--2.0-dc2626?style=flat-square)](../LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-16a34a?style=flat-square&logo=rust)
![المنصة](https://img.shields.io/badge/platform-Linux-9333ea?style=flat-square&logo=linux)

</div>

---

## اللغة

<a href="COMMANDS.md">🇬🇧 English</a> · <a href="COMMANDS_AR.md">🇸🇦 العربية</a>

---

تقبل جميع الأوامر `--backend PATH` لاستخدام شجرة backend مبنية مسبقًا بدلًا من
`~/.local/share/macxvm/backend/current`.

## host وbackend

| الأمر | الغرض |
|---|---|
| `macxvm doctor [--json]` | Kernel وKVM وudmabuf وعدد map وVulkan/NVIDIA ومجموعة kvm والجلسة والقرص وreims-ctl وbackend وتبعيات البناء. |
| `macxvm setup [--name mac]` | فحص host → backend → VM → installer → provisioning؛ ويطبع الخطوة التالية. |
| `macxvm backend build --yes [--force] [--source DIR] [--skip-qemu] [--dry-run]` | استنساخ backend المثبّت وتطبيق الرقع وبناؤه ونشره. |
| `macxvm backend verify` | تجزئات manifest، وreims-ctl doctor/gpus، وجهاز QEMU، وVulkan. |
| `macxvm backend adopt PATH` | كتابة manifest لbackend مبني محليًا وتوجيه `current` إليه. |
| `macxvm backend notices` | التزامات GPL/LGPL الخاصة بالإصدارات المثبّتة. |
| `macxvm devices NAME` | إعدادات GPU والشاشة والصوت والشبكة وUSB والقرص النشطة. |

```sh
macxvm doctor
macxvm backend build --yes
macxvm backend verify
```

## دورة حياة VM

| الأمر | الغرض |
|---|---|
| `macxvm create NAME [--macos VERSION] [--cpus N] [--memory SIZE] [--disk-size SIZE] [--ssh-port PORT] [--gpu N] [--displays N] [--resolution WxH] [--audio] [--network] [--mac MAC] [--start] [--no-vnc]` | إنشاء VM وإضافة مقبس VNC بلا واجهة. |
| `macxvm start NAME` | التشغيل عبر reims-ctl. |
| `macxvm stop NAME [--force]` | إيقاف سلس عبر daemon أو reims-ctl. |
| `macxvm status` | سرد أجهزة VM الخاصة بـreims-ctl. |
| `macxvm logs NAME [--serial] [--lines N]` | متابعة سجل QEMU أو السجل التسلسلي. |
| `macxvm recover NAME [--json]` | إزالة مقابس QMP/VNC/daemon وملفات pid القديمة بعد انهيار. |

يختار `create` منفذ SSH حرًا على loopback ما لم يعطّله `--ssh-port 0`.

## وقت التشغيل

| الأمر | الغرض |
|---|---|
| `macxvm daemon start NAME [--ssh-user USER] [--key PATH]` | تشغيل الوسيط الخاص بكل VM. |
| `macxvm auto NAME [--ssh-user USER] [--guest-user USER] [--open]` | انتظار SSH، ثم provisioning، ثم تشغيل daemon، وتحديث مكتبة التطبيقات، وفتح نوافذ التطبيقات اختياريًا. |
| `macxvm daemon status NAME` | الاستعلام من الوسيط. |
| `macxvm daemon stop NAME` | إيقاف الوسيط دون إيقاف QEMU. |
| `macxvm desktop NAME [--ssh-user USER] [--key PATH]` | نافذة GTK لسطح المكتب الكامل (installer/Finder/recovery). |
| `macxvm apps open NAME` | نوافذ rootless لكل نافذة تطبيق في guest. |
| `macxvm apps list [--refresh]` | مكتبة التطبيقات المخزّنة مؤقتًا؛ `--refresh` يعيد الفحص. |
| `macxvm apps launch BUNDLE` | التشغيل عبر bundle ID والإبلاغ عن نافذة مفقودة. |
| `macxvm apps windows` | قائمة نوافذ guest. |
| `macxvm apps shortcut BUNDLE` | كتابة اختصار `.desktop` وأيقونة PNG مخزّنة مؤقتًا. |
| `macxvm apps install FILE.dmg\|.pkg` | نسخ installer إلى guest، ثم `hdiutil`/`installer`. |
| `macxvm provision NAME [--ssh-user USER] [--key PATH] [--guest-user USER] [--password PW] [--create-user] [--auto-login]` | المفتاح، وRemote Login، وsudo، وsleep، وbackdrop، وJXA reporter. |
| `macxvm ssh-key [--path PATH]` | إنشاء/طباعة مفتاح Ed25519 الخاص بـMacXVM. |
| `macxvm pause NAME` / `macxvm resume NAME` | أمرا QMP `stop`/`cont` عبر الوسيط. |
| `macxvm idle NAME [--pause-after S] [--stop-after S] [--interval S]` | الإيقاف المؤقت عند عدم فتح أي نافذة تطبيق؛ تُعدّ أعطال installer/reporter نشاطًا. |

تحتاج أوامر daemon وdesktop/app إلى تشغيل VM. يبدأ `desktop` و`apps open`
الـdaemon عند الطلب. يمكن فحص واجهة التحكم D-Bus باستخدام
`busctl --user introspect org.macxvm.Daemon /org/macxvm/Daemon`.

## التكامل

| الأمر | الغرض |
|---|---|
| `macxvm clipboard get\|set\|watch\|sync` | نص عادي (1 MiB) عبر `pbpaste`/`pbcopy`؛ يستخدم `sync` الأمر `wl-clipboard` أو `xclip` مع كتم الحلقة. |
| `macxvm share add PATH [--name NAME] [--readonly] [--port N]` | إدراج دليل host في WebDAV على loopback. |
| `macxvm share show` / `remove NAME` | إدارة المشاركات. |
| `macxvm share serve` | تقديم كل المشاركات على loopback وطباعة أوامر guest. |
| `macxvm share mount NAME` | تثبيت كل مشاركة عند `~/MacXVM/<name>` عبر `10.0.2.2`. |
| `macxvm share login NAME` | تثبيت LaunchAgent في guest يثبّت المشاركات عند تسجيل الدخول. |
| `macxvm camera list` / `attach NAME --device videoN` / `detach ...` | تمرير V4L2 عبر USB عند الطلب. |
| `macxvm audio status` | أجهزة الإخراج/الإدخال في guest. |
| `macxvm audio gui` | sink/source الافتراضي لـPipeWire/PulseAudio في host. |
| `macxvm settings show NAME` | التفضيلات المحلية وإعدادات reims-ctl. |
| `macxvm settings set NAME ...` | التفضيلات المحلية وموارد/أجهزة reims-ctl. |
| `macxvm settings gui` | نافذة إعدادات GTK. |
| `macxvm usb [NAME] [--add DEVICE] [--remove DEVICE]` | تمرير USB عبر reims-ctl. |

تشمل الإعدادات المحلية `--pause-idle` و`--idle-pause` و`--idle-stop`
و`--start-at-login` و`--modifier command|windows`. وتشمل إعدادات reims-ctl وحدات
CPU والذاكرة والدقة وGPU والشاشات والصوت وbackend الصوت ومتحكم القرص والشبكة
وMAC ومنفذ SSH وborderless والتقاط الصور والسجلات ومستوى السجل ومهلة الإيقاف
وبيئة QEMU والوسائط الإضافية. تنطبق أعلام الصوت والسجل على VM قيد التشغيل؛ ولا
تُخزَّن كتفضيلات محلية.

## العمليات

| الأمر | الغرض |
|---|---|
| `macxvm bench NAME [--seconds N] [--json]` | معدل الإطارات وزمن الاستجابة من الإدخال إلى الإطار عبر daemon. |
| `macxvm soak NAME [--minutes N] [--json]` | تقرير استقرار ضمن `~/.local/share/macxvm/soak/`. |
| `macxvm accept NAME [--perf-seconds N] [--soak-minutes N] [--app BUNDLE] [--json]` | فحوص قبول العتاد وتقرير JSON. |
| `macxvm diagnose [--name NAME] [--ssh-user USER] [--key PATH] [--output DIR] [--json]` | أرشيف تشخيصي منقّح. |
| `macxvm update check MANIFEST --public-key KEY` | التحقق من manifest تحديث موقّع. |
| `macxvm update apply MANIFEST --public-key KEY --yes` | التحقق والتنزيل وفحص التجزئة واستبدال الملف التنفيذي؛ يرفض العمل عند وجود VM/daemon قيد التشغيل. |

## أمثلة

```sh
macxvm create mac --macos tahoe --start
macxvm desktop mac
macxvm provision mac
macxvm apps open mac
macxvm bench mac --seconds 10
macxvm accept mac --perf-seconds 10 --json
macxvm share add ~/Documents --name docs --readonly
macxvm share serve
macxvm share mount mac
macxvm diagnose --name mac
```

الصيغة `macxvm apps --name mac open` هي صيغة الخيار قبل الأمر الفرعي التي
يستخدمها manager ومدخلات `.desktop`.
