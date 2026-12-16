# Strata · Türkçe

[Windows x64 paketini indir](https://github.com/cyberpsychodev/strata-json/releases/latest/download/strata-windows-x64.zip), ZIP dosyasını çıkar ve **strata.exe** dosyasını aç. Rust kurman gerekmez. **strata-json.exe** komut satırı aracıdır.

![Strata masaüstü arayüzü](docs/overview.png)

- **Open file** ile bir dosya seç veya dosyayı pencereye bırak.
- **Paste JSON** ile bir API yanıtını yapıştır ve **Analyze** düğmesine bas.
- **Mixed** aynı alanda birden çok veri türü olan kayıtları bulmana yardım eder.
- **Incomplete** boşta kalan alanları gösterir. **Null** açıkça null yazılan, **Missing** ise hiç gelmeyen anahtarları sayar.
- **Filled** başlığına tıklayınca en düşük doluluk oranları en üste gelir.
- **Export report** tüm alanların özetini JSON olarak kaydeder.

Örnek olarak paketteki `events.ndjson` dosyasını aç. Üç kayıttan birinde puan sayısal, birinde null, birinde eksik. Bu yüzden `score` doluluk oranı %33,3 görünür.

Uygulama 5 MiB boyuta ve 2.000 üst düzey alana kadar UTF-8 veriyi yerel olarak işler. İç içe nesneleri ve dizileri tek alan olarak sayar. Windows masaüstü sürümü OpenGL destekli bir grafik sürücüsü gerektirir.

[Derleme ve komut satırı kullanımı](README.md)
