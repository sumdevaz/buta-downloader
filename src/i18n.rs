use crate::models::{Lang, LogKind};

pub fn format_log(lang: Lang, kind: &LogKind) -> String {
    match kind {
        LogKind::Ready => match lang {
            Lang::Az => "Buta Downloader hazırdır.".into(),
            Lang::Tr => "Buta Downloader hazır.".into(),
            Lang::En => "Buta Downloader is ready.".into(),
            Lang::Ru => "Buta Downloader готов.".into(),
        },
        LogKind::Queued { title, format, quality } => match lang {
            Lang::Az => format!("Növbəyə əlavə edildi: {title} ({format} · {quality})"),
            Lang::Tr => format!("Kuyruğa eklendi: {title} ({format} · {quality})"),
            Lang::En => format!("Queued: {title} ({format} · {quality})"),
            Lang::Ru => format!("Добавлено в очередь: {title} ({format} · {quality})"),
        },
        LogKind::YtdlpMissing => match lang {
            Lang::Az => "yt-dlp tapılmadı, ən son versiya yüklənir...".into(),
            Lang::Tr => "yt-dlp bulunamadı, en son sürüm indiriliyor...".into(),
            Lang::En => "yt-dlp not found, downloading latest version...".into(),
            Lang::Ru => "yt-dlp не найден, загрузка последней версии...".into(),
        },
        LogKind::YtdlpOutdated { version } => match lang {
            Lang::Az => format!("Sistemdəki yt-dlp köhnədir ({version}), ən son versiya yüklənir..."),
            Lang::Tr => format!("Sistemdeki yt-dlp eski ({version}), en son sürüm indiriliyor..."),
            Lang::En => format!("System yt-dlp is outdated ({version}), downloading latest..."),
            Lang::Ru => format!("Системный yt-dlp устарел ({version}), загрузка последней версии..."),
        },
        LogKind::YtdlpReady { version } => match lang {
            Lang::Az => format!("yt-dlp hazırdır: v{version}"),
            Lang::Tr => format!("yt-dlp hazır: v{version}"),
            Lang::En => format!("yt-dlp ready: v{version}"),
            Lang::Ru => format!("yt-dlp готов: v{version}"),
        },
        LogKind::YtdlpUpdated { version } => match lang {
            Lang::Az => format!("yt-dlp yeniləndi: v{version}"),
            Lang::Tr => format!("yt-dlp güncellendi: v{version}"),
            Lang::En => format!("yt-dlp updated: v{version}"),
            Lang::Ru => format!("yt-dlp обновлён: v{version}"),
        },
        LogKind::UpdateError { error } => match lang {
            Lang::Az => format!("Yeniləmə xətası: {error}"),
            Lang::Tr => format!("Güncelleme hatası: {error}"),
            Lang::En => format!("Update failed: {error}"),
            Lang::Ru => format!("Ошибка обновления: {error}"),
        },
        LogKind::Downloading { title } => match lang {
            Lang::Az => format!("Yüklənir: {title}"),
            Lang::Tr => format!("İndiriliyor: {title}"),
            Lang::En => format!("Downloading: {title}"),
            Lang::Ru => format!("Загрузка: {title}"),
        },
        LogKind::DownloadingItem { pos, total, title } => match lang {
            Lang::Az => format!("[{pos}/{total}] Yüklənir: {title}"),
            Lang::Tr => format!("[{pos}/{total}] İndiriliyor: {title}"),
            Lang::En => format!("[{pos}/{total}] Downloading: {title}"),
            Lang::Ru => format!("[{pos}/{total}] Загрузка: {title}"),
        },
        LogKind::SkippedItem { pos, total, error } => match lang {
            Lang::Az => format!("Keçildi ({pos}/{total}): {error}"),
            Lang::Tr => format!("Atlandı ({pos}/{total}): {error}"),
            Lang::En => format!("Skipped ({pos}/{total}): {error}"),
            Lang::Ru => format!("Пропущено ({pos}/{total}): {error}"),
        },
        LogKind::Error { error } => match lang {
            Lang::Az => format!("Xəta: {error}"),
            Lang::Tr => format!("Hata: {error}"),
            Lang::En => format!("Error: {error}"),
            Lang::Ru => format!("Ошибка: {error}"),
        },
        LogKind::Completed { title } => match lang {
            Lang::Az => format!("Tamamlandı: {title}"),
            Lang::Tr => format!("Tamamlandı: {title}"),
            Lang::En => format!("Completed: {title}"),
            Lang::Ru => format!("Завершено: {title}"),
        },
    }
}

pub fn tr(lang: Lang, key: &str) -> &'static str {
    match (lang, key) {
        (Lang::Az, "subtitle") => "Video və musiqi yükləyici",
        (Lang::Tr, "subtitle") => "Video ve müzik indirici",
        (Lang::En, "subtitle") => "Video & audio downloader",
        (Lang::Ru, "subtitle") => "Загрузчик видео и музыки",

        (Lang::Az, "settings") => "Ayarlar",
        (Lang::Tr, "settings") => "Ayarlar",
        (Lang::En, "settings") => "Settings",
        (Lang::Ru, "settings") => "Настройки",

        (Lang::Az, "mode_url") => "Link / Playlist",
        (Lang::Tr, "mode_url") => "URL / Playlist",
        (Lang::En, "mode_url") => "URL / Playlist",
        (Lang::Ru, "mode_url") => "Ссылка / Плейлист",

        (Lang::Az, "mode_search") => "Axtarış",
        (Lang::Tr, "mode_search") => "Arama",
        (Lang::En, "mode_search") => "Search",
        (Lang::Ru, "mode_search") => "Поиск",

        (Lang::Az, "platforms_1000") => "1000+ Platforma",
        (Lang::Tr, "platforms_1000") => "1000+ Platform",
        (Lang::En, "platforms_1000") => "1000+ Platforms",
        (Lang::Ru, "platforms_1000") => "1000+ платформ",

        (Lang::Az, "url_hint") => "Link yapışdırın və ya mahnı / video adı yazın...",
        (Lang::Tr, "url_hint") => "Bağlantı yapıştırın veya şarkı / video adı yazın...",
        (Lang::En, "url_hint") => "Paste a link or type a song / video name...",
        (Lang::Ru, "url_hint") => "Вставьте ссылку или введите название песни / видео...",

        (Lang::Az, "search_hint") => "Mahnı adı, ifaçı və ya video axtarın...",
        (Lang::Tr, "search_hint") => "Şarkı adı, sanatçı veya video arayın...",
        (Lang::En, "search_hint") => "Search for songs, artists, or videos...",
        (Lang::Ru, "search_hint") => "Поиск песен, исполнителей или видео...",

        (Lang::Az, "paste") => "Yapışdır",
        (Lang::Tr, "paste") => "Yapıştır",
        (Lang::En, "paste") => "Paste",
        (Lang::Ru, "paste") => "Вставить",

        (Lang::Az, "preview") => "Önizləmə",
        (Lang::Tr, "preview") => "Önizle",
        (Lang::En, "preview") => "Preview",
        (Lang::Ru, "preview") => "Обзор",

        (Lang::Az, "search_btn") => "Axtar",
        (Lang::Tr, "search_btn") => "Ara",
        (Lang::En, "search_btn") => "Search",
        (Lang::Ru, "search_btn") => "Найти",

        (Lang::Az, "search_source") => "Axtarış Mənbəyi:",
        (Lang::Tr, "search_source") => "Arama Kaynağı:",
        (Lang::En, "search_source") => "Search Source:",
        (Lang::Ru, "search_source") => "Источник поиска:",

        (Lang::Az, "studio_options") => "Format və Emal Seçimləri",
        (Lang::Tr, "studio_options") => "Format ve İşleme Seçenekleri",
        (Lang::En, "studio_options") => "Format & Processing Options",
        (Lang::Ru, "studio_options") => "Формат и параметры обработки",

        (Lang::Az, "video") => "Video",
        (Lang::Tr, "video") => "Video",
        (Lang::En, "video") => "Video",
        (Lang::Ru, "video") => "Видео",

        (Lang::Az, "audio") => "Musiqi (Audio)",
        (Lang::Tr, "audio") => "Müzik (Ses)",
        (Lang::En, "audio") => "Audio (Music)",
        (Lang::Ru, "audio") => "Музыка (Аудио)",

        (Lang::Az, "format") => "Format",
        (Lang::Tr, "format") => "Format",
        (Lang::En, "format") => "Format",
        (Lang::Ru, "format") => "Формат",

        (Lang::Az, "quality") => "Keyfiyyət",
        (Lang::Tr, "quality") => "Kalite",
        (Lang::En, "quality") => "Quality",
        (Lang::Ru, "quality") => "Качество",

        (Lang::Az, "trim_title") => "Zaman Aralığı Kəsmə (İstəyə bağlı)",
        (Lang::Tr, "trim_title") => "Zaman Aralığı Kesme (İsteğe bağlı)",
        (Lang::En, "trim_title") => "Trim Time Range (Optional)",
        (Lang::Ru, "trim_title") => "Обрезка по времени (необязательно)",

        (Lang::Az, "trim_start") => "00:00 (Başlanğıc)",
        (Lang::Tr, "trim_start") => "00:00 (Başlangıç)",
        (Lang::En, "trim_start") => "00:00 (Start)",
        (Lang::Ru, "trim_start") => "00:00 (Начало)",

        (Lang::Az, "trim_end") => "Sonadək (Bitiş)",
        (Lang::Tr, "trim_end") => "Sona kadar (Bitiş)",
        (Lang::En, "trim_end") => "End (Full)",
        (Lang::Ru, "trim_end") => "До конца (Конец)",

        (Lang::Az, "extras") => "Əlavə seçimlər",
        (Lang::Tr, "extras") => "Ek seçenekler",
        (Lang::En, "extras") => "Extras",
        (Lang::Ru, "extras") => "Дополнительно",

        (Lang::Az, "embed_thumb") => "Albom qapağı / Üz şəkli göm",
        (Lang::Tr, "embed_thumb") => "Albüm kapağı / Küçük resim göm",
        (Lang::En, "embed_thumb") => "Embed cover art / thumbnail",
        (Lang::Ru, "embed_thumb") => "Встроить обложку / превью",

        (Lang::Az, "embed_meta") => "ID3 Metadata (İfaçı, Başlıq)",
        (Lang::Tr, "embed_meta") => "ID3 Metadata (Sanatçı, Başlık)",
        (Lang::En, "embed_meta") => "Embed ID3 metadata & chapters",
        (Lang::Ru, "embed_meta") => "ID3 метаданные (Исполнитель, Название)",

        (Lang::Az, "subtitles") => "Altyazıları yüklə (SRT)",
        (Lang::Tr, "subtitles") => "Altyazıları indir (SRT)",
        (Lang::En, "subtitles") => "Download subtitles (SRT)",
        (Lang::Ru, "subtitles") => "Скачать субтитры (SRT)",

        (Lang::Az, "sponsorblock") => "SponsorBlock (Reklamı kəs)",
        (Lang::Tr, "sponsorblock") => "SponsorBlock (Sponsoru kes)",
        (Lang::En, "sponsorblock") => "SponsorBlock (Cut sponsors)",
        (Lang::Ru, "sponsorblock") => "SponsorBlock (Вырезать рекламу)",

        (Lang::Az, "folder") => "Yükləmə Qovluğu",
        (Lang::Tr, "folder") => "İndirme Klasörü",
        (Lang::En, "folder") => "Download Folder",
        (Lang::Ru, "folder") => "Папка загрузки",

        (Lang::Az, "browse") => "Seç",
        (Lang::Tr, "browse") => "Seç",
        (Lang::En, "browse") => "Browse",
        (Lang::Ru, "browse") => "Выбрать",

        (Lang::Az, "change") => "Dəyiş",
        (Lang::Tr, "change") => "Değiştir",
        (Lang::En, "change") => "Change",
        (Lang::Ru, "change") => "Изменить",

        (Lang::Az, "download_now") => "Yükləməni Başlat",
        (Lang::Tr, "download_now") => "İndirmeyi Başlat",
        (Lang::En, "download_now") => "Start Download",
        (Lang::Ru, "download_now") => "Начать загрузку",

        (Lang::Az, "download_selected") => "Seçilənləri Yüklə",
        (Lang::Tr, "download_selected") => "Seçilenleri İndir",
        (Lang::En, "download_selected") => "Download Selected",
        (Lang::Ru, "download_selected") => "Скачать выбранные",

        (Lang::Az, "queue") => "Növbə",
        (Lang::Tr, "queue") => "Kuyruk",
        (Lang::En, "queue") => "Queue",
        (Lang::Ru, "queue") => "Очередь",

        (Lang::Az, "history") => "Tarixçə",
        (Lang::Tr, "history") => "Geçmiş",
        (Lang::En, "history") => "History",
        (Lang::Ru, "history") => "История",

        (Lang::Az, "clear") => "Təmizlə",
        (Lang::Tr, "clear") => "Temizle",
        (Lang::En, "clear") => "Clear",
        (Lang::Ru, "clear") => "Очистить",

        (Lang::Az, "console") => "Sistem Gündəliyi",
        (Lang::Tr, "console") => "Sistem Günlüğü",
        (Lang::En, "console") => "System Console",
        (Lang::Ru, "console") => "Системный журнал",

        (Lang::Az, "empty_queue_title") => "Yükləmə növbəsi boşdur",
        (Lang::Tr, "empty_queue_title") => "İndirme kuyruğu boş",
        (Lang::En, "empty_queue_title") => "Download queue is empty",
        (Lang::Ru, "empty_queue_title") => "Очередь загрузок пуста",

        (Lang::Az, "empty_queue_desc") => "YouTube, TikTok, Instagram, X, SoundCloud və ya digər platformalardan link yapışdırıb yükləməyə başlayın.",
        (Lang::Tr, "empty_queue_desc") => "YouTube, TikTok, Instagram, X, SoundCloud veya diğer sitelerden bağlantı yapıştırıp indirmeyi başlatın.",
        (Lang::En, "empty_queue_desc") => "Paste any link from YouTube, TikTok, Instagram, X, SoundCloud, or 1,000+ supported sites to begin.",
        (Lang::Ru, "empty_queue_desc") => "Вставьте ссылку с YouTube, TikTok, Instagram, X, SoundCloud или введите название для поиска.",

        (Lang::Az, "empty_hist_title") => "Hələ tarixçə yoxdur",
        (Lang::Tr, "empty_hist_title") => "Henüz geçmiş yok",
        (Lang::En, "empty_hist_title") => "No history yet",
        (Lang::Ru, "empty_hist_title") => "История пока пуста",

        (Lang::Az, "empty_hist_desc") => "Tamamlanmış video və musiqi faylları sürətli açılış üçün burada saxlanılır.",
        (Lang::Tr, "empty_hist_desc") => "Tamamlanan video ve müzik dosyaları hızlı erişim için burada listelenir.",
        (Lang::En, "empty_hist_desc") => "Completed video and audio files appear here for instant playback.",
        (Lang::Ru, "empty_hist_desc") => "Завершённые загрузки видео и музыки появятся здесь для быстрого открытия.",

        (Lang::Az, "st_queued") => "Növbədə",
        (Lang::Tr, "st_queued") => "Sırada",
        (Lang::En, "st_queued") => "Queued",
        (Lang::Ru, "st_queued") => "В очереди",

        (Lang::Az, "st_fetching") => "Analiz edilir",
        (Lang::Tr, "st_fetching") => "Bilgi alınıyor",
        (Lang::En, "st_fetching") => "Inspecting",
        (Lang::Ru, "st_fetching") => "Анализ",

        (Lang::Az, "st_downloading") => "Yüklənir",
        (Lang::Tr, "st_downloading") => "İndiriliyor",
        (Lang::En, "st_downloading") => "Downloading",
        (Lang::Ru, "st_downloading") => "Загрузка",

        (Lang::Az, "st_processing") => "Çevrilir",
        (Lang::Tr, "st_processing") => "Dönüştürülüyor",
        (Lang::En, "st_processing") => "Converting",
        (Lang::Ru, "st_processing") => "Конвертация",

        (Lang::Az, "st_completed") => "Tamamlandı",
        (Lang::Tr, "st_completed") => "Tamamlandı",
        (Lang::En, "st_completed") => "Completed",
        (Lang::Ru, "st_completed") => "Готово",

        (Lang::Az, "st_cancelled") => "Ləğv edildi",
        (Lang::Tr, "st_cancelled") => "İptal edildi",
        (Lang::En, "st_cancelled") => "Cancelled",
        (Lang::Ru, "st_cancelled") => "Отменено",

        (Lang::Az, "st_error") => "Xəta",
        (Lang::Tr, "st_error") => "Hata",
        (Lang::En, "st_error") => "Failed",
        (Lang::Ru, "st_error") => "Ошибка",

        (Lang::Az, "cancel") => "Ləğv et",
        (Lang::Tr, "cancel") => "İptal",
        (Lang::En, "cancel") => "Cancel",
        (Lang::Ru, "cancel") => "Отмена",

        (Lang::Az, "retry") => "Yenidən",
        (Lang::Tr, "retry") => "Tekrar",
        (Lang::En, "retry") => "Retry",
        (Lang::Ru, "retry") => "Повтор",

        (Lang::Az, "open_file") => "Aç",
        (Lang::Tr, "open_file") => "Aç",
        (Lang::En, "open_file") => "Open",
        (Lang::Ru, "open_file") => "Открыть",

        (Lang::Az, "open_folder") => "Qovluq",
        (Lang::Tr, "open_folder") => "Klasör",
        (Lang::En, "open_folder") => "Folder",
        (Lang::Ru, "open_folder") => "Папка",

        (Lang::Az, "select_all") => "Hamısını seç",
        (Lang::Tr, "select_all") => "Tümünü seç",
        (Lang::En, "select_all") => "Select all",
        (Lang::Ru, "select_all") => "Выбрать все",

        (Lang::Az, "select_none") => "Seçimi sil",
        (Lang::Tr, "select_none") => "Seçimi kaldır",
        (Lang::En, "select_none") => "Clear",
        (Lang::Ru, "select_none") => "Сбросить",

        (Lang::Az, "dir_app_dl") => "download",
        (Lang::Tr, "dir_app_dl") => "download",
        (Lang::En, "dir_app_dl") => "download",
        (Lang::Ru, "dir_app_dl") => "download",

        (Lang::Az, "dir_downloads") => "Yükləmələr",
        (Lang::Tr, "dir_downloads") => "İndirilenler",
        (Lang::En, "dir_downloads") => "Downloads",
        (Lang::Ru, "dir_downloads") => "Загрузки",

        (Lang::Az, "dir_music") => "Musiqi",
        (Lang::Tr, "dir_music") => "Müzik",
        (Lang::En, "dir_music") => "Music",
        (Lang::Ru, "dir_music") => "Музыка",

        (Lang::Az, "dir_videos") => "Videolar",
        (Lang::Tr, "dir_videos") => "Videolar",
        (Lang::En, "dir_videos") => "Videos",
        (Lang::Ru, "dir_videos") => "Видео",

        (Lang::Az, "dir_desktop") => "İş Masası",
        (Lang::Tr, "dir_desktop") => "Masaüstü",
        (Lang::En, "dir_desktop") => "Desktop",
        (Lang::Ru, "dir_desktop") => "Рабочий стол",

        (Lang::Az, "cookie_none") => "Çərəz: Aktiv deyil",
        (Lang::Tr, "cookie_none") => "Çerez: Kapalı",
        (Lang::En, "cookie_none") => "Cookies: Disabled",
        (Lang::Ru, "cookie_none") => "Куки: выключены",

        (Lang::Az, "cookie_file") => "Çərəz: cookie.txt aktivdir",
        (Lang::Tr, "cookie_file") => "Çerez: cookie.txt aktif",
        (Lang::En, "cookie_file") => "Cookies: cookie.txt active",
        (Lang::Ru, "cookie_file") => "Куки: cookie.txt активен",

        (Lang::Az, "cookie_browser") => "Çərəz: Brauzer",
        (Lang::Tr, "cookie_browser") => "Çerez: Tarayıcı",
        (Lang::En, "cookie_browser") => "Cookies: Browser",
        (Lang::Ru, "cookie_browser") => "Куки: Браузер",

        (Lang::Az, "settings_title") => "Sistem və Çərəz Ayarları",
        (Lang::Tr, "settings_title") => "Sistem ve Çerez Ayarları",
        (Lang::En, "settings_title") => "System & Cookie Settings",
        (Lang::Ru, "settings_title") => "Настройки системы и куки",

        (Lang::Az, "cookie_mode_lbl") => "Çərəz Rejimi (Hesab Girişi / Yaş Məhdudiyyəti / Instagram & TikTok)",
        (Lang::Tr, "cookie_mode_lbl") => "Çerez Modu (Hesap Girişi / Yaş Sınırı / Instagram & TikTok)",
        (Lang::En, "cookie_mode_lbl") => "Cookie Mode (Auth / Age-gated / Instagram & TikTok)",
        (Lang::Ru, "cookie_mode_lbl") => "Режим куки (Вход / Возрастное ограничение / Instagram и TikTok)",

        (Lang::Az, "cookie_path_lbl") => "Çərəz Faylının Yolu (Netscape .txt)",
        (Lang::Tr, "cookie_path_lbl") => "Çerez Dosyası Yolu (Netscape .txt)",
        (Lang::En, "cookie_path_lbl") => "Cookie File Path (Netscape .txt)",
        (Lang::Ru, "cookie_path_lbl") => "Путь к файлу куки (Netscape .txt)",

        (Lang::Az, "filename_tpl_lbl") => "Fayl Adlandırma Şablonu",
        (Lang::Tr, "filename_tpl_lbl") => "Dosya Adlandırma Şablonu",
        (Lang::En, "filename_tpl_lbl") => "Filename Template",
        (Lang::Ru, "filename_tpl_lbl") => "Шаблон имени файла",

        (Lang::Az, "playlist_sub_lbl") => "Playlist yükləyərkən ayrıca alt-qovluq yarat",
        (Lang::Tr, "playlist_sub_lbl") => "Playlist indirirken ayrı alt klasör oluştur",
        (Lang::En, "playlist_sub_lbl") => "Create subfolder when downloading playlists",
        (Lang::Ru, "playlist_sub_lbl") => "Создавать подпапку для плейлистов",

        (Lang::Az, "sub_langs_lbl") => "Altyazı Dilləri (vergüllə)",
        (Lang::Tr, "sub_langs_lbl") => "Altyazı Dilleri (virgülle)",
        (Lang::En, "sub_langs_lbl") => "Subtitle Languages (comma-separated)",
        (Lang::Ru, "sub_langs_lbl") => "Языки субтитров (через запятую)",

        (Lang::Az, "proxy_lbl") => "Proxy Server (İstəyə bağlı)",
        (Lang::Tr, "proxy_lbl") => "Proxy Sunucusu (İsteğe bağlı)",
        (Lang::En, "proxy_lbl") => "Proxy Server (Optional)",
        (Lang::Ru, "proxy_lbl") => "Прокси-сервер (необязательно)",

        (Lang::Az, "update_engine") => "yt-dlp Mühərrikini İndi Yenilə",
        (Lang::Tr, "update_engine") => "yt-dlp Motorunu Şimdi Güncelle",
        (Lang::En, "update_engine") => "Update yt-dlp Engine Now",
        (Lang::Ru, "update_engine") => "Обновить yt-dlp сейчас",

        (Lang::Az, "updating") => "Yenilənir...",
        (Lang::Tr, "updating") => "Güncelleniyor...",
        (Lang::En, "updating") => "Updating...",
        (Lang::Ru, "updating") => "Обновление...",

        (Lang::Az, "close_save") => "Yadda Saxla və Bağla",
        (Lang::Tr, "close_save") => "Kaydet ve Kapat",
        (Lang::En, "close_save") => "Save & Close",
        (Lang::Ru, "close_save") => "Сохранить и закрыть",

        (Lang::Az, "err_empty") => "Zəhmət olmasa keçərli bir URL və ya axtarış sözü daxil edin.",
        (Lang::Tr, "err_empty") => "Lütfen geçerli bir URL veya arama sorgusu girin.",
        (Lang::En, "err_empty") => "Please enter a valid URL or search query.",
        (Lang::Ru, "err_empty") => "Введите корректную ссылку или поисковый запрос.",

        (Lang::Az, "pasted_toast") => "Mübadilə buferindən yapışdırıldı",
        (Lang::Tr, "pasted_toast") => "Panodan yapıştırıldı",
        (Lang::En, "pasted_toast") => "Pasted from clipboard",
        (Lang::Ru, "pasted_toast") => "Вставлено из буфера обмена",

        (Lang::Az, "queued_toast") => "Yükləmə növbəsinə əlavə olundu",
        (Lang::Tr, "queued_toast") => "İndirme kuyruğuna eklendi",
        (Lang::En, "queued_toast") => "Added to download queue",
        (Lang::Ru, "queued_toast") => "Добавлено в очередь загрузок",

        (_, _) => "",
    }
}

pub fn platform_display_name(key: &str) -> &'static str {
    match key {
        "youtube" => "YouTube",
        "youtube_music" => "YouTube Music",
        "tiktok" => "TikTok",
        "instagram" => "Instagram",
        "twitter" => "X / Twitter",
        "soundcloud" => "SoundCloud",
        "facebook" => "Facebook",
        "twitch" => "Twitch",
        "reddit" => "Reddit",
        "pinterest" => "Pinterest",
        "vimeo" => "Vimeo",
        "dailymotion" => "Dailymotion",
        "bilibili" => "Bilibili",
        "bandcamp" => "Bandcamp",
        "vk" => "VK Video",
        "kick" => "Kick",
        _ => "Universal Link",
    }
}

pub fn detect_platform(input: &str) -> Option<&'static str> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }
    let lower = trimmed.to_lowercase();
    let without_scheme = lower
        .strip_prefix("https://")
        .or_else(|| lower.strip_prefix("http://"))
        .unwrap_or(&lower);
    let host = without_scheme.split('/').next().unwrap_or("");
    if !host.contains('.') {
        return None;
    }

    if host.ends_with("music.youtube.com") {
        Some("youtube_music")
    } else if host.ends_with("youtube.com") || host.ends_with("youtu.be") {
        Some("youtube")
    } else if host.ends_with("tiktok.com") {
        Some("tiktok")
    } else if host.ends_with("instagram.com") || host.ends_with("instagr.am") {
        Some("instagram")
    } else if host.ends_with("x.com") || host.ends_with("twitter.com") || host == "t.co" {
        Some("twitter")
    } else if host.ends_with("soundcloud.com") || host.ends_with("snd.sc") {
        Some("soundcloud")
    } else if host.ends_with("facebook.com") || host.ends_with("fb.watch") || host.ends_with("fb.com") {
        Some("facebook")
    } else if host.ends_with("twitch.tv") {
        Some("twitch")
    } else if host.ends_with("reddit.com") || host.ends_with("redd.it") {
        Some("reddit")
    } else if host.contains("pinterest.") || host == "pin.it" {
        Some("pinterest")
    } else if host.ends_with("vimeo.com") {
        Some("vimeo")
    } else if host.ends_with("dailymotion.com") || host == "dai.ly" {
        Some("dailymotion")
    } else if host.ends_with("bilibili.com") || host == "b23.tv" {
        Some("bilibili")
    } else if host.ends_with("bandcamp.com") {
        Some("bandcamp")
    } else if host.ends_with("vk.com") || host.ends_with("vkvideo.ru") {
        Some("vk")
    } else if host.ends_with("kick.com") {
        Some("kick")
    } else if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        Some("generic")
    } else {
        None
    }
}
