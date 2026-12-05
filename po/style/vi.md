Notes for the machine translator on Vietnamese. Written in English, because the model reads it.

These rules are drawn from what is already shipped in `po/vi.po` and `doc/readme-vi.md`. Where those disagree with each other, the majority use was chosen and the choice is noted. Where the shipped text has a plain mistranslation, the correct term is given here and the wrong one is marked "never". The base is the Microsoft Vietnamese Style Guide and Microsoft terminology, because most Paperback users are on Windows.

## Register and style

- Paperback is the name of the app. Keep it in English everywhere, also in titles. Never translate it as `Bìa mềm`, `bản bìa mềm` or `phiên bản bìa mềm`: "Restore Paperback" is `Khôi phục Paperback`, "View Help in Paperback" is `Xem trợ giúp trong Paperback`, "{} - Paperback" is `{} - Paperback`.
- Address the reader as `bạn`, and only where the English says "you" or "your". The catalog does this in 39 of 41 strings with "you", and adds `bạn` to almost no string that lacks it. "Would you like to report the problem?" is `Bạn có muốn báo cáo sự cố này không?`; "You're not signed in to Scribe." is `Bạn chưa đăng nhập vào Scribe.` An English instruction with no "you" stays a bare imperative with no pronoun: "Type a pattern for the rule." is `Nhập một mẫu cho quy tắc.`
- Never use `quý vị`, `anh/chị` or `tôi` for the reader. `tôi` appears only where the English says "me" or "my" from the user's side: "My Documents" is `Tài liệu của tôi`, "Email me when a conversion is complete" is `Gửi email cho tôi khi chuyển đổi hoàn tất`.
- "Please" is `Vui lòng`, as in every shipped string with "Please": "Please select a bookmark to jump to." is `Vui lòng chọn một dấu trang để nhảy đến.`, "Please try again." is `Vui lòng thử lại.` Do not add `Vui lòng` or `Hãy` where the English has no "Please". `Hãy` is acceptable only for a follow-up instruction after an error, where the shipped text already uses it: `Không thể sao chép; hãy đặt phần đầu của vùng chọn trước.`
- Yes/no questions take the `có ... không?` frame: "Are you sure you want to remove ...?" is `Bạn có chắc chắn muốn xóa ... không?` A short question with no "you" stays short: "Download it anyway?" is `Vẫn tải xuống?`
- Do not add `của bạn` where the English has no "your", and do not add `các` or `những` before a noun the English does not mark as plural. "Converting it uses %d page." is `Chuyển đổi sẽ dùng %d trang.`
- Write plain modern Vietnamese, not literal word-for-word English. "Go back in history" is `Quay lại vị trí trước`, never `Hãy quay trở lại quá khứ`. "Find next match" is `Tìm kết quả khớp tiếp theo`, never `trận đấu` (a sports match).
- Spell with the traditional tone placement that the catalog uses throughout: `xóa`, `hóa`, `tùy`, `hủy`, `thủy`. Never `xoá`, `hoá`, `tuỳ`, `huỷ`.

## Interface labels

- Menu items, buttons and commands start with the verb, with no pronoun and no `hãy`: `Mở tài liệu`, `Đóng tất cả`, `Xuất sang HTML...`, `Đặt dấu trang tạm thời`, `Kiểm tra cập nhật`.
- Window and dialog titles, tab names and field labels are noun phrases: `Thông tin tài liệu`, `Từ điển phát âm`, `Mật khẩu tài liệu`, `Trang bắt đầu:`
- Checkbox labels are a verb phrase or a noun phrase, following the English: "Start maximized" is `Khởi động ở chế độ toàn màn hình`, "Word wrap" is `Tự động ngắt dòng`. Never put the answer word `Có` or `Không` in front.
- Status-bar help text that describes a command is a verb phrase without a final period, like the English: "Close the current document" is `Đóng tài liệu hiện tại`.
- In Vietnamese the modifier follows the noun. "Previous X" and "Next X" as labels are `X trước` and `X tiếp theo`: `Trang trước`, `Dấu trang tiếp theo`, `Tiêu đề cấp 2 trước`. Never `Trước X`.
- "No X." announcements are `Không có X.`: `Không có dấu trang.`, `Không có tiêu đề cấp %d.` "No previous X." is `Không có X trước đó.`, "No next X." is `Không có X tiếp theo.`
- "Go to X" is `Chuyển đến X` (22 shipped uses, against 16 for `Đi đến`/`Đi tới` and none correct for `Truy cập`, which means "access" and is wrong here). "Jump to X" is `Nhảy đến X`. "Go back" and "Go forward" are `Quay lại` and `Tiến tới`. "Navigate by X" is `Điều hướng theo X`.
- "Toggle X" is `Bật/tắt X`: `Bật/tắt dấu trang`, `Bật/tắt tự động ngắt dòng`. "X on." and "X off." announcements are `Bật X.` and `Tắt X.`
- Confirmation of something the user just did starts with `Đã`: "Bookmark removed." is `Đã xóa dấu trang.`, "Temporary bookmark set." is `Đã đặt dấu trang tạm thời.`, "Sign-in cancelled." is `Đã hủy đăng nhập.` Do not use the passive with `bị` for a neutral action: never `Các tài liệu gần đây đã bị xóa.` A count keeps its number first, with `được`: "%d character copied." is `%d ký tự được sao chép.`
- Progress messages start with `Đang`: "Downloading update..." is `Đang tải bản cập nhật...`
- TalkBack action labels (Android strings whose comment says "read as double tap to ...") are spoken after `Nhấn đúp để`. Write them as a lower-case verb phrase that completes that sentence: "go to heading" is `chuyển đến tiêu đề`, "open" is `mở`, "edit rule" is `chỉnh sửa quy tắc`. VoiceOver custom action names and accessibility labels are spoken alone: write them like a button, in sentence case: `Thu gọn`, `Mở rộng`, `Đóng tìm kiếm`.
- In the readme, name menus, dialogs and settings with the exact wording from `po/vi.po`, so the manual matches the program: `menu Tệp`, `hộp thoại "Tất cả tài liệu"`.

## Errors

- "Failed to X", "Couldn't X", "Could not X", "Can't X" and "Cannot X" are all `Không thể X`, as in 66 of 71 shipped strings: `Không thể lưu hình ảnh.`, `Không thể gửi báo cáo: %s`. With a subject, keep it in front: "Paperback couldn't open your browser." is `Paperback không thể mở trình duyệt của bạn.` Never `Tải tài liệu thất bại.`; write `Không thể tải tài liệu.`
- "Could not find X" and "X not found" are `Không tìm thấy X`: `Không tìm thấy tệp: {}`
- A noun with "failed" and no verb ("OCR failed.", "Signature verification failed") is `X không thành công`: `OCR không thành công.`, `Xác minh chữ ký không thành công`.
- "Invalid X" is `X không hợp lệ`. "Error loading document: {}" is `Lỗi tải tài liệu: {}`.
- Keep a lower-case first letter when the English has one: those strings are joined onto a longer message. "the download was cancelled" is `đã hủy tải xuống`.

## Capitalisation and names

- Sentence case for every label, button, menu item, title and heading: capitalise only the first word and proper names. "Previous Heading Level 1" is `Tiêu đề cấp 1 trước`, never `Tiêu Đề Cấp 1 Trước`. About 680 shipped labels are in sentence case and about 100 are in title case; the title-case ones are mistakes. This applies to readme headings too: `Khả năng tương thích với trình đọc màn hình`.
- A Vietnamese UI name quoted inside a sentence keeps the capital on its first word only: `danh sách Tài liệu gần đây`.
- Product, format and service names keep their own spelling and are never translated: Paperback, Scribe, Scribe for Documents, EPUB, PDF, DAISY, MOBI, FB2, RTF, XPS, HTML, Markdown, OCR, Batch OCR, URL, ZIP, RAR, PATH, Windows, macOS, iOS, Android, Linux, VoiceOver, TalkBack, NVDA, JAWS, Tesseract, App Store, Google Play. Windows names that Vietnamese Windows leaves in English stay English too: `Start Menu`.
- A format name comes after its classifier noun, never before it: `tệp PDF`, `tài liệu PDF`, `sách EPUB`, `tệp HTML`, `định dạng Markdown`, `tệp .paperback`. "PDF file is empty" is `Tệp PDF trống`.
- Braille is written `Braille` with a capital, as in the catalog and the readme: `bảng Braille`, `mã Braille`, `màn hình Braille`. Never `chữ nổi` beside it, and never `sách nổi` or `màn hình nổi`.

## Punctuation

- Quotation marks in the catalog are the curly pair `“…”` (U+201C, U+201D), as in 3 of the 4 shipped strings with quotes: `quyền “Truy cập tất cả tệp”`. Never `„…“` or `«…»`. In the readme keep the straight `"…"` that the English source and the shipped readme use throughout.
- Keep the three-dot ellipsis `...` exactly where the English has it, on menu items that open a dialog and on progress messages: `Mở...`, `Cài đặt...`, `Đang kết nối...`. Do not drop it and do not add it.
- Keep colons, final periods and trailing spaces exactly as the English has them. A label ending in a colon keeps it: `&Mật khẩu:`
- Keep the ampersand in a title when the English has one: "Pattern & Replacement" is `Mẫu & thay thế`.
- Decimal numbers and times stay as the English writes them in the interface (`1.5×`, `1:23:45`), because they match the values the program accepts.

## Keyboard keys and access keys

- Key names inside backticks stay exactly as the English writes them: `Ctrl+O`, `Shift+F3`, `Alt`, `Enter`, `Esc`, `Insert+6`, `Cmd`, `Option`. That is what the menus show. In running text the catalog also keeps the English key name: "Press Enter to OCR" is `Nhấn Enter để OCR`. The key labels in the shortcut dialog (`&Ctrl`, `&Alt`, `&Shift`, `&Win`, `&Cmd`, `&Option`) are never translated, and `Space` stays English because the shortcut field recognises only the English word.
- Desktop labels mark their access key with `&`. Put it on a letter of the Vietnamese label, never where it sat in the English. Prefer the first letter of the most important word, usually the verb or the head noun: `&Mở...`, `&Tải lại`, `&Xóa tất cả`, `Bộ &lọc:`.
- Never put `&` before a letter with a diacritic or a tone mark, and that includes `đ` and `Đ`: those cannot be typed with Alt on most keyboards. Use another plain letter of the label instead: "&Close" is `Đó&ng`, not `&Đóng`; "&Set Temporary Bookmark" is `Đặt dấu trang &tạm thời`. About 1 in 10 shipped access keys break this; do not copy them.
- Avoid a letter already used by another item in the same menu or dialog. Digits in a label may carry the key, as in English: `Tiêu đề cấp &1 trước`.
- Exactly one `&` per label, and none in strings that have none in English.

## Placeholders and plurals

- Keep every placeholder exactly: `%s`, `%d`, `{}`, `{0}`, `%s%`. Do not translate, reorder by number, or drop one. Keep a space between a placeholder and the Vietnamese word next to it: `sau %d phút`, never `sau%dphút`.
- "%d of %d" and "{} of {}" counts are `%d trên %d` and `{} trên {}`: "Checking %d of %d: %s" is `Đang kiểm tra %d trên %d: %s`. The catalog's `%d của %d` is a word-for-word calque; do not repeat it.
- Vietnamese has one plural form (`nplurals=1`). Write `msgstr[0]` only, with no plural marker after a number: `%d tài liệu.`, `%d trang`, `1 cuốn sách`, `{} cuốn sách`.
- Some English strings end in an invisible separator (U+2063) to keep two otherwise identical messages apart. Keep it at the end of the translation too.

## Glossary

English → Vietnamese. Use these consistently. Menu bar names and their access keys, exactly as shipped (keep them, even though two sit on a diacritic and `C` and `D` each appear twice; do not copy that elsewhere):

- File → `&Tệp`; Edit → `&Chỉnh sửa`; View → `&Xem`; Go → `&Điều hướng`; Bookmarks → `&Dấu trang`; Audio → `&Âm Thanh` (the menu only; everywhere else `Âm thanh`); Tools → `&Công cụ`; Services → `&Dịch vụ`; Help → `&Trợ giúp`
- Go (the button that jumps, and the shortcut category) → `Đi`; the Go menu in running text → `menu Điều hướng`

Terms:

- about Paperback → `Giới thiệu về Paperback`
- access key → `phím truy cập`; keyboard shortcut, shortcut → `phím tắt`, never `lối tắt` (that is a file shortcut, as in `lối tắt Start Menu`)
- announce → `thông báo`, never `công bố`
- application → `ứng dụng`
- apply to → `áp dụng cho`, never `đăng ký`
- archive → `kho lưu trữ`; comic archive → `kho lưu trữ truyện tranh`; comic → `truyện tranh`
- audio → `âm thanh`; audio narration → `phần tường thuật âm thanh`; audio book → `sách nói`
- batch OCR → `Batch OCR` (kept English in 6 of 7 shipped uses)
- book → `sách`, counted `cuốn sách`
- bookmark → `dấu trang`; note → `ghi chú`; bookmark note → `ghi chú dấu trang`; bookmark with note → `dấu trang có ghi chú`; temporary bookmark → `dấu trang tạm thời`
- braille display → `màn hình Braille`
- browser → `trình duyệt`; file manager → `trình quản lý tệp`; in-app file browser → `trình duyệt tệp trong ứng dụng`
- cancel → `Hủy`; OK → `OK`, never `Được rồi`; yes/no → `Có`/`Không`
- caret → `con trỏ`; selection → `vùng chọn`; selection start → `đầu vùng chọn`
- character → `ký tự`, never `nhân vật`
- clipboard → `bảng nhớ tạm`
- comment (in a document) → `bình luận`; speaker notes → `ghi chú của diễn giả`
- container → `vùng chứa` (7 uses across catalog and readme), never `thùng chứa`; keep `container` only in file names such as `container.xml`
- context menu → `menu ngữ cảnh`; menu → `menu`; dialog → `hộp thoại`; tab → `tab`, never `thẻ`
- convert → `chuyển đổi`
- document → `tài liệu`; document data → `dữ liệu tài liệu`; document info → `thông tin tài liệu`
- download → `tải xuống`; upload → `tải lên`
- elements list → `danh sách phần tử`; element → `phần tử`, never `thành phần`
- export → `xuất`; import → `nhập`, never `nhập khẩu`
- file → `tệp`, never `tệp tin` or `file`; folder → `thư mục`; path → `đường dẫn`
- find → `tìm`; find next/previous → `Tìm tiếp theo`/`Tìm trước`; match (search result) → `kết quả khớp`; match case → `Phân biệt chữ hoa/thường`; whole word → `toàn bộ từ`; regular expression → `biểu thức chính quy`
- figure → `hình minh họa`, never `số liệu`; image, picture → `hình ảnh`
- font → `phông chữ`, never `Font`
- full screen → `toàn màn hình`
- heading → `tiêu đề`; heading level 2 → `tiêu đề cấp 2`
- help → `trợ giúp`
- line → `dòng`; page → `trang`; percent → `phần trăm`; paragraph → `đoạn văn`; section → `phần`
- link → `liên kết`; web link → `liên kết web`
- list → `danh sách`; list item → `mục danh sách`; table → `bảng`; separator → `dấu phân cách`; formula → `công thức`
- log → `nhật ký`; log level → `mức ghi nhật ký`
- minutes (unit) → `phút`, never `biên bản`
- navigation unit → `đơn vị điều hướng`, never `bộ điều hướng`; wrap navigation → `điều hướng xoay vòng`
- OCR → `OCR`; recognize (text) → `nhận dạng`
- open from URL → `Mở từ URL`; open as → `Mở dưới dạng`
- pitch → `cao độ`, never `góc nghiêng`; rate, speech rate → `tốc độ`, never `tỷ lệ`; voice → `giọng nói`, never `tiếng nói`; speech engine → `công cụ đọc`, never `động cơ`
- play → `Phát`, never `Chơi`; pause → `Tạm dừng`; play sample → `Phát mẫu`; sample → `mẫu`
- plain text → `văn bản thuần túy`
- read aloud → `Đọc to`; text to speech → `chuyển văn bản thành lời nói`
- reading bar → `thanh đọc`; reading position → `vị trí đọc`
- recent documents → `tài liệu gần đây`; reopen last closed → `Mở lại tài liệu vừa đóng`
- reload → `tải lại`
- remove, delete → `xóa`
- report a problem → `Báo cáo sự cố`
- reveal file in folder → `Hiển thị tệp trong thư mục`
- scan → `quét`; scanner → `máy quét`
- screen reader → `trình đọc màn hình`
- seek (audio) → `tua`, never `tìm kiếm`; seek forward/backward → `tua tới`/`tua lùi`; audio seek amount → `mức tua âm thanh`
- settings → `Cài đặt`; options → `Tùy chọn`
- show → `hiển thị`
- sign in, sign out → `đăng nhập`, `đăng xuất`
- sleep timer → `hẹn giờ tắt` (7 of 10 shipped uses start this way), never `hẹn giờ ngủ` or `hẹn giờ tắt máy`
- slide → `trang chiếu`
- speech dictionary → `Từ điển phát âm`; rule → `quy tắc`, never `quy định`; pattern → `mẫu`; replacement → `thay thế`
- swipe → `vuốt`; double-tap → `nhấn đúp`
- system tray → `khay hệ thống`; system-wide → `toàn hệ thống`
- table of contents → `mục lục`
- trash (Scribe) → `Thùng rác`
- untitled → `Chưa đặt tên`
- update → `cập nhật`; check for updates → `Kiểm tra cập nhật`
- volume (loudness) → `âm lượng`; volume (of a book) → `tập`
- word count → `số từ`; words per minute → `số từ mỗi phút`
- word wrap → `tự động ngắt dòng` (6 uses across catalog and readme, against 5 for `tự động xuống dòng`)
