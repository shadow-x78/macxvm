<div align="center">

# البنية المعمارية - MacXVM

[![الإصدار](https://img.shields.io/badge/version-1.2.5-2563eb?style=flat-square&logo=semver)](../CHANGELOG.md)
[![الرخصة](https://img.shields.io/badge/license-Apache--2.0-dc2626?style=flat-square)](../LICENSE)
![Rust](https://img.shields.io/badge/rust-1.85%2B-16a34a?style=flat-square&logo=rust)
![المنصة](https://img.shields.io/badge/platform-Linux-9333ea?style=flat-square&logo=linux)

</div>

---

## اللغة

<a href="ARCHITECTURE.md">🇬🇧 English</a> · <a href="ARCHITECTURE_AR.md">🇸🇦 العربية</a>

---

MacXVM منتج أصلي يعمل في فضاء المستخدم على Linux. وهو لا يحوّل سطح مكتب
Linux إلى جهاز افتراضي، ولا يغلّف متصفحًا، ولا يربط backend بترخيص GPL داخل
host المرخّص بـ Apache-2.0.

## العمليات

```
GTK4 manager / desktop / app windows (macxvm-ui, macxvm-cli)
        │ control socket (JSON)        │ frame socket (RGBA header + pixels)
macxvm-daemon (per VM, one per running guest)
        │ QMP · VNC · SSH
QEMU + reims-vgpu (pinned, built at setup)
        │ Vulkan / NVDEC
NVIDIA GPU
```

- `macxvm-daemon` هو **المالك الوحيد** لاتصالات QMP وVNC وSSH الخاصة بالـ VM.
  فسطح المكتب، ومضيف نوافذ التطبيقات، ومراقب الخمول، وأمر الإيقاف المؤقت،
  وقياس الأداء، كلها تمر عبر control socket الخاص به. وبذلك لا يرى QEMU
  عميلَي QMP في آن واحد، ويكون استرداد host بعد النوم إعادة اتصال داخل
  daemon.
- يبثّ broker إطارات VNC، مع بديل احتياطي عبر `screendump` في QMP عندما
  يقبل خادم VNC المثبّت عميلًا لكنه لا يسلّم framebuffer كاملًا.
- يحمل **frame socket** إطارات ثنائية فقط: ترويسة من 16 بايت تضم
  magic/width/height/length يتبعها بكسل RGBA. ولا تعبر الإطارات D-Bus أو
  قناة التحكم JSON أبدًا. ولكل مشترك قناة تتسع لإطار واحد؛ والعميل البطيء
  يُسقط الإطارات بدل أن يعيق قارئ VNC.
- **control socket** بصيغة JSON مفصولة بأسطر جديدة. ويحمل الحالة، والإيقاف
  المؤقت، والاستئناف، وإيقاف التشغيل، والخروج، والإدخال، والنوافذ،
  والتطبيقات، والحافظة، والتشغيل، والصوت، والمثبّت، وزمن الاستجابة،
  والإغلاق. ولا يحمل البكسل مطلقًا.
- تُصدَّر واجهة التحكم نفسها على session bus باسم
  `org.macxvm.Daemon` عند المسار `/org/macxvm/Daemon` (الطرق `Ping`،
  `Status`، `Pause`، `Resume`، `PowerDown`، `Shutdown`، `Latency`،
  `Windows`، `Apps`، `Audio`، `Installer`، `ClipboardGet`،
  `ClipboardSet`، `Launch`، `Input`). وD-Bus للتحكم فقط؛ أما الإطارات
  فتبقى على socket الثنائي.
- تستخدم الواجهة GTK4 مع Wayland وX11. وهي تقتطع كل نافذة guest من
  framebuffer الكامل، وتُمرّر أحداث المؤشر عبر منطقة المحتوى الملائمة
  لنسبة الأبعاد مضافًا إليها أصل guest، وتترجم قيم مفاتيح GTK إلى مواضع
  evdev وQKeyCodes. ويمكن لسياسة المفاتيح المعدِّلة أن تبدّل Ctrl وSuper.
- نافذة سطح المكتب الكامل هي المثبّت، وFinder، وSystem Settings، ووضع
  الاسترداد، والبديل عند الفشل.

## Backend

يستنسخ `macxvm backend build` شجرتي reims-vgpu وmetal2vulkan المثبّتتين،
ويطبّق قسم `[patch]` الخاص بـ patched-metal2vulkan، ويجلب `vendor/qemu` عند
تثبيت QEMU المحدد، ويطبّق رقع WSM الثلاث الخاصة بـ Linux، ثم يشغّل
`scripts/install-ctl.sh` الخاص بالمشروع الأصلي مع متغيرات معزولة هي
`XDG_DATA_HOME` و`XDG_CACHE_HOME` و`CARGO_INSTALL_ROOT` و`CARGO_TARGET_DIR`.

تُنشر النتيجة تحت `~/.local/share/macxvm/backend/<revision>/` مع
`bin/reims-ctl` و`qemu/` و`manifest.json`. ويُشغَّل `reims-ctl` دائمًا
بالمتغير `REIMS_CTL_QEMU=<backend>/qemu/bin/qemu-system-x86_64`، فتكون
QEMU المثبّتة هي المستخدمة. ويبقى دليل VM وملف `vm.toml` ملكًا لـ reims-ctl.

تعيش قيم التثبيت وبصمات الرقع في `third_party/revisions.toml`
و`patches/SHA256SUMS` وmanifest الـ backend المولّد. وأي رقعة لم تعد
تُطبَّق توقف البناء قبل نشر أي شيء.

## دورة حياة VM

يملك `reims-ctl` تعريف VM وعملية QEMU. ويضيف MacXVM socket VNC بلا واجهة
عبر `reims-ctl set --env REIMS_VGPU_WINDOW=0 --extra-args "-vnc unix:<vm>/vnc.sock"`.
ويبقى QMP عند `<vm>/qmp.sock` (أو البديل في دليل runtime للمسارات
الطويلة). وتتبع control وframe sockets الخاصة بـ daemon القاعدة نفسها.

يختار `macxvm create` منفذ SSH حرًا على loopback ويسجله في `vm.toml`.
وينسخ `macxvm provision` مفتاح Ed25519 مولّدًا، ويفعّل Remote Login، ويمنح
sudo بلا كلمة مرور، ويعطّل النوم، ويضبط خلفية فاتحة، ويثبّت مُبلّغ نوافذ
JXA.

## السلامة والحدود

- كل إطار ومستطيل وstride وسطر JSON وعدد نوافذ وحمولة حافظة وجسم ملف
  ومسار تثبيت محدود بحدود قبل التخصيص.
- قوائم النوافذ ونتائج التطبيقات بيانات guest غير موثوقة. ويقيّد host
  الإحداثيات في حدود framebuffer ويُسقط المدخلات المشوّهة.
- أوامر SSH متجهات وسائط أو سكربتات shell مقتبسة صراحةً؛ ولا يُوصَل أي
  مسار من host داخل guest لأغراض التثبيت.
- يربط WebDAV على loopback فقط، ويتطلب token لكل تثبيت، ويرفض اجتياز
  المسارات وهروب symlink.
- تُخفي التشخيصات الأرقام التسلسلية وOSK وكلمات المرور والـ tokens
  وترويسات التفويض ومفاتيح SSH.
- يتحقق التحديث الذاتي من manifest موقّع بـ Ed25519، ويرفض العمل أثناء
  تشغيل VM أو daemon، ويستبدل الملف التنفيذي الحالي فقط؛ ويبقى قرص VM
  دون مساس.

## نموذج الفشل

- إعادة تشغيل guest أو خروج QEMU: يختفي socket الـ VNC؛ وبعد خمس محاولات
  فحص بلا نتيجة يتوقف daemon وتُغلق نوافذ host.
- نوم host: يعيد VNC الاتصال ما دام socket موجودًا؛ ويعيد QMP الاتصال عند
  الأمر التالي ويحاول مرة واحدة.
- انهيار: يزيل `macxvm recover` ملفات socket القديمة الخاصة بـ
  QMP/VNC/daemon وملفات pid، دون المساس أبدًا بـ QEMU تعمل.
- واجهة بطيئة: تُسقط الإطارات؛ ويبقى الإدخال والتحكم سريعي الاستجابة.
- جهاز مفقود: تعيد مسارات الكاميرا وV4L2 فقط خطأً صريحًا؛ ولا يُمس guest
  أو VM.

## الحالة

```
~/.local/share/reims-ctl/vms/<name>/   # reims-ctl owns it
~/.local/share/macxvm/backend/<rev>/   # pinned build + manifest
~/.local/share/macxvm/
  logs/ diagnostics/ acceptance/ soak/ apps/ icons/ share/
~/.config/macxvm/settings.json         # local preferences
```

daemon لكل مستخدم. لا يوجد daemon بصلاحيات root ولا مساعد setuid.
