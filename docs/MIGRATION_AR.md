# الانتقال من منتج Go/AMD-VFIO

تنفيذ Go محفوظ في وسم `legacy-go-final`. ولا يُوسَّع، ولا يمكن تحويل ما لديه
من VMs إلى runtime reims-vgpu الأصلي.

## ما الذي تغيّر

| القديم | الأصلي |
|---|---|
| ملف Go التنفيذي، وGPU من AMD عبر VFIO | ملفات Rust التنفيذية، وNVIDIA عبر reims-vgpu + Vulkan |
| كان `macxvm` يدير QEMU مباشرة | يملك `reims-ctl` الـ VM؛ ويملك daemon اتصالات QMP/VNC/SSH |
| سطح مكتب كامل واحد | نوافذ تطبيقات بلا root + بديل سطح المكتب الكامل |
| صور OpenCore من شجرة Go | صورة OpenCore من reims-ctl/reims-util |
| أقراص VM من AMD/VFIO | غير قابلة للتحويل؛ أنشئ VM جديدة |

## استرداد المنتج القديم

```sh
git switch --detach legacy-go-final
# or: git worktree add /tmp/macxvm-legacy legacy-go-final
```

يحتوي الوسم على المصادر، ووثائق Go، وسجل التغييرات، ورخصة MIT، وسياسة
الأمان، ودليل المساهمة. وتوجد نسخ من الوثائق في `docs/legacy-go/`.

## الانتقال إلى runtime الأصلي

1. شغّل `macxvm doctor`؛ وأصلح إخفاقات kernel وKVM وudmabuf وVulkan/NVIDIA
   وعدد map.
2. شغّل `macxvm backend build --yes`، ثم `macxvm backend verify`.
3. شغّل `macxvm create mac --macos tahoe --start`.
4. أكمل تثبيت macOS في `macxvm desktop mac`.
5. شغّل `macxvm provision mac` و`macxvm apps list --refresh`.
6. شغّل `macxvm apps open mac` للحصول على نوافذ بلا root.
7. شغّل `macxvm accept mac --perf-seconds 10` قبل الاعتماد عليه.

لا تنسخ صورة OpenCore قديمة من AMD/VFIO أو هوية أو NVRAM إلى VM تابعة
لـ reims-ctl. ويمكن نقل الملفات الشخصية عبر مشاركة الملفات الخاصة بـ
guest أو عبر مشاركة جديدة بعد تجهيز VM الجديدة.

## الترخيص

كان منتج Go القديم بترخيص MIT. وشيفرة host الأصلية بترخيص Apache-2.0.
ويبقى reims-vgpu وQEMU وmetal2vulkan عمليات بناء منفصلة بترخيص GPL/LGPL من
مصدر مثبّت.
