<!-- machine-translated from doc/changelog.md (source-hash: 1484ef05ce777b06; sections: c43d03e2,e4f1f136,8a420561,436e75b4,329278e6,f0374440,62e84dea,6bbe9088,19cc14d9,7ad955dc,3543aacf,4b749787,36d411fa,99db8b67,ce69b2d9,f9fbbaaa,80b572d9,2ddd81eb,4045d9a6,b99edfe2,e2f39871,0a55e308,d89c8565); please review and edit as needed -->

# Nhật ký thay đổi

## Phiên bản 1.4

### Đã thêm

#### Sách có nhiều phiên bản
* Một tệp EPUB chứa nhiều hơn một phiên bản của nội dung, chẳng hạn như một cuốn tiểu thuyết và bản dịch của nó, hoặc một cuốn Kinh Thánh với nhiều bản, sẽ mở ở phiên bản dành cho ngôn ngữ của bạn. `F8` và `Shift+F8` chuyển đến phiên bản tiếp theo và phiên bản trước, đồng thời giữ bạn ở cùng một đoạn văn, còn `Ctrl+F8` (`Cmd+F8` trên macOS) liệt kê tất cả các phiên bản. Paperback ghi nhớ phiên bản bạn chọn, và các dấu trang cùng ghi chú của bạn được mang theo sang từng phiên bản.
* Trên iOS và Android, những cuốn sách này mở bằng ngôn ngữ trên điện thoại của bạn.

#### Android
* Giao diện mới với màu sắc riêng của Paperback, có Trang giấy ấm áp và lựa chọn phông chữ serif cho nội dung sách.
* Công tắc Nghe và Đọc bên dưới các tab thay thế các mục chế độ trong menu. Chế độ Nghe hiển thị chương và một đoạn văn lớn hơn, kèm thanh trượt trong sách.
* Chế độ Đọc hiển thị hình ảnh của sách, với phần mô tả làm chú thích.
* Khi chưa mở sách nào, Paperback cho biết nó có thể làm gì, và đưa ra các lựa chọn Mở sách và Thử một cuốn sách mẫu.

#### Toán học
* Tùy chọn "Show math as", trong tab Tài liệu của Cài đặt, và trong Cài đặt trên iOS và Android, ghi công thức dưới dạng AsciiMath, từ ngữ thuần túy, Braille Nemeth hoặc Unified English Braille. Đọc to luôn đọc chúng bằng lời.
* Trên iOS và Android, nhấn vào một công thức, hoặc dùng thao tác Hiển thị công thức, sẽ mở công thức đó riêng.

#### Đọc và chọn

* `F6` chọn thêm mỗi lần bạn nhấn: từ, câu, dòng, đoạn văn, trang, rồi toàn bộ tài liệu. `Shift+F6` quay lại một bước, và `Ctrl+F6` đọc vùng chọn. Trên macOS và Linux không có bước chọn dòng.
* Công cụ > Xuất vùng chọn chỉ lưu phần văn bản bạn đã chọn, dưới dạng văn bản thuần túy, HTML hoặc Markdown.
* Giới hạn độ dài dòng, trong tab Giao diện của Cài đặt, giữ các dòng ở mức xấp xỉ số ký tự bạn chọn. Trình đọc màn hình cũng đọc các dòng ngắn hơn.
* Dùng màu giấy, trong cài đặt màu nền, tạo một trang có màu ấm phù hợp với màu chữ của bạn.
* Ẩn hình ảnh và hình minh họa, trong tab Tài liệu của Cài đặt, và trong Cài đặt trên iOS và Android, loại bỏ hình ảnh cùng phần mô tả của chúng khỏi văn bản.
* Xóa dòng trống khỏi tài liệu TXT và RTF, ở cùng những nơi đó, loại bỏ mọi dòng trống. Hãy tắt tùy chọn này với những cuốn sách chỉ đánh dấu đoạn văn bằng một dòng trống, chẳng hạn như sách của Project Gutenberg.
* Trên Windows và macOS, việc tắt "Đánh dấu liên kết trong văn bản", trong tab Tài liệu của Cài đặt, khiến trình đọc màn hình không đọc "liên kết" khi bạn đọc. Bạn vẫn có thể di chuyển đến các liên kết và mở chúng.

#### Đọc to
* Trên Windows, các bộ tổng hợp giọng nói SAPI 4, chẳng hạn như Microsoft Sam, Mary và Mike, TruVoice và IBM ViaVoice, có thể đọc to. Sau khi cài đặt một bộ như vậy, SAPI 4 sẽ trở thành một công cụ riêng trong tab Âm thanh của Cài đặt. Nếu một bộ tổng hợp giọng nói cũ bị treo, sách của bạn vẫn mở và việc đọc vẫn tiếp tục.
* Trên Windows, các giọng nói SAPI 5 32-bit được liệt kê cùng với các giọng nói khác trong SAPI 5. Tên của mỗi giọng nói cho biết đó là 32-bit hay 64-bit, và một hộp kiểm sẽ ẩn các giọng nói 32-bit vốn cũng có phiên bản 64-bit.

#### Braille
* Sách Braille tiếng Anh mở bằng mã mà chúng được viết, EBAE hoặc UEB. Nếu Paperback chọn sai, hãy chọn mã của sách trong Xem > Mã Braille.
* Chữ đậm, chữ nghiêng và gạch chân trong sách Braille được hiển thị, và được giữ lại trong các bản xuất HTML và Markdown.

#### Scribe for Documents
* Thanh trạng thái hiển thị mức độ đã chuyển đổi của một tệp PDF.
* Lưu thành, trong Tài liệu của tôi, lưu một tài liệu đã chuyển đổi dưới dạng sách EPUB, tài liệu Word, tệp PDF, trang web, tệp Braille, sách nói DAISY, âm thanh MP3 hoặc sách MOBI.

#### Định dạng mới
* Sách Kurzweil 1000 (`.kes`), cùng với dấu trang, liên kết và ghi chú của sách. Lần đầu tiên, sách sẽ mở ở vị trí mà Kurzweil 1000 đã dừng lại.
* Các tệp âm thanh FLAC, Ogg, Opus, WAV, AIFF và M4A đơn lẻ, với các chương trong tệp Opus, Ogg và FLAC.
* Tệp Braille từ Duxbury và MicroBraille (`.brl`).
* Mẫu Word và OpenDocument, sách `.prc` và `.htmlz` của Calibre.

#### iOS
* Mục lục cho biết mỗi chương bắt đầu ở vị trí nào trong sách.
* Mục Nghe hiển thị bạn đã đọc đến đâu trong chương, ngay bên dưới thanh trượt.

#### Chung
* Một bố cục trang giữ các dòng tách riêng theo đúng thứ tự trong PDF, không tìm cột, nên một bảng có ô xuống dòng thành nhiều dòng vẫn giữ từng ô liền nhau. Bố cục này nằm trong tab Tài liệu của Cài đặt và trong Xem > Bố cục trang, và cài đặt cũ từng giữ các dòng tách riêng nay được chuyển sang đó. `pb --layout drawn-lines` cũng làm điều tương tự.
* Mở lại với bảng mã, trong menu Xem, và trong Tùy chọn khác trên iOS và Android, đặt bảng mã ký tự cho một tài liệu văn bản, HTML, Markdown hoặc reStructuredText có chữ hiển thị sai. `pb --encoding` cũng làm điều tương tự, và `pb --list-encodings` liệt kê các bảng mã.

#### pb
* `--lines` và `--percent` chỉ chuyển đổi một phần của tài liệu, giống như `--pages`.
* `--language` chọn phiên bản của sách sẽ được chuyển đổi, dành cho sách có nhiều phiên bản bằng các ngôn ngữ khác nhau.

### Đã thay đổi
* Tài liệu được mở ở chế độ nền, nên Paperback không còn bị treo khi mở tài liệu lớn. Tài liệu mở chậm sẽ hiển thị một cửa sổ có nút Hủy. Khi khởi động, tài liệu bạn đọc gần nhất sẽ được mở trước.
* Việc thay đổi cài đặt, hoặc một tệp bị thay đổi trên ổ đĩa, không còn làm Paperback bị treo trong lúc ứng dụng đọc lại các tài liệu của bạn.
* Trên macOS, Cài đặt là một cửa sổ tùy chọn gốc của hệ thống. Mỗi thay đổi được áp dụng ngay khi bạn thực hiện, và bạn có thể để cửa sổ này mở trong lúc đọc.
* Các nút trong hộp thoại nêu rõ chức năng của chúng, chẳng hạn như Đi, Mở, Lưu hoặc Bắt đầu, thay vì OK. Trên macOS, Mục lục không có nút nào, và các hộp thoại trước đây chỉ có nút Đóng đã không còn nút này: `Return` chuyển đến một mục, và `Escape` đóng hộp thoại.
* Trên Windows, các menu hiển thị từng phím tắt đúng như bố cục bàn phím của bạn.
* Một phím tắt cần có tài liệu đang mở sẽ thông báo điều đó khi không có tài liệu nào, thay vì không làm gì.
* Các tiêu đề có thêm khoảng trống phía trên, và chế độ xem đọc có lề rộng hơn.
* Các hình vẽ nét không có nền được vẽ màu sáng trên trang tối, trên Windows, macOS và iOS.
* Nhiều dòng trống liên tiếp trong tệp TXT hoặc RTF được hiển thị thành một dòng.
* Công thức được đọc nhanh hơn, và nhiều ký hiệu hơn được nhận dạng.
* Các tệp văn bản dùng bảng mã cũ hơn, chẳng hạn như Windows-1250 hoặc Windows-1251, được nhận dạng thường xuyên hơn khi chúng ở ngôn ngữ mà Paperback hoặc hệ thống của bạn được đặt.

### Đã sửa

#### Chung
* Dấu trang, ghi chú và vị trí đọc của bạn vẫn giữ nguyên trên đúng các từ khi văn bản của tài liệu thay đổi, chẳng hạn khi tệp được chỉnh sửa hoặc khi một cài đặt làm thay đổi cách đọc tài liệu.
* Một tài liệu bị hỏng trước đây có thể làm Paperback đóng đột ngột, nay chỉ không mở được.
* Paperback không còn tiếp tục chạy sau khi cửa sổ của nó đóng để cập nhật trong lúc một hộp thoại đang mở.
* Các tệp PDF dài có nhiều hình ảnh mở nhanh hơn nhiều.

#### Tài liệu
* Sách Audible ở định dạng xHE-AAC và một số tệp Audible M4B khác giờ đã phát được thay vì im lặng.
* Danh sách tác vụ Markdown cho biết từng mục đã được chọn hay chưa.
* Tính năng xuất Markdown ghi ra danh sách thực sự, cùng với các cấp lồng nhau và số thứ tự.
* Các từ ngắn trong một số tệp PDF, chẳng hạn như tệp được tạo bằng `ps2pdf` của Ghostscript, không còn dính liền nhau nữa.
* Các liên kết trợ giúp của Windows dẫn đến giữa chừng một chủ đề đã hoạt động.
* Các trang PDF đọc theo cột: chỉ số trên, chẳng hạn như số 2 trong O(n²), nằm lại trong dòng của nó thay vì bị đọc ở một dòng riêng, và số trang đặt bên cạnh dòng văn bản cuối cùng được loại bỏ thay vì bị đọc giữa câu.

#### macOS
* VoiceOver không còn khiến Paperback ngừng phản hồi trong những cuốn sách có nhiều liên kết.
* Tiêu đề trong Mục lục và Thành phần không còn bị chỉnh sửa nhầm nữa.

#### iOS và Android
* Mục lục hiển thị ngay các chương của một cuốn sách khi tất cả đều nằm dưới một mục.
* iOS: sách nói nghe hay hơn, cả ở tốc độ bình thường lẫn khi tăng tốc.
* iOS: các giọng nói có tên trông giống nhau, chẳng hạn như Classic Voices, hiển thị tên đầy đủ.

## Phiên bản 1.3

### Ngày thêm

#### iOS
* Một nút chuyển Nghe và Đọc bên dưới các tab thay thế các mục chế độ trong menu. Nghe hiển thị chương và một đoạn dài hơn, cùng thanh trượt xuyên suốt cuốn sách, và các nút điều khiển của thanh đọc trông giống như nút bấm.
* Đọc hiển thị hình ảnh của sách, kèm phần mô tả làm chú thích.
* Màu sắc riêng của Paperback, Trang giấy ấm áp, và lựa chọn phông chữ có chân cho văn bản sách. Trên iPad, các dòng giữ được độ rộng thoải mái.
* Khi chưa mở sách nào, Paperback cho biết nó làm được gì, đề xuất Mở sách, và đề xuất Thử một cuốn sách mẫu, mở ra bản Alice's Adventures in Wonderland có minh họa.

#### Quét

* Lưu bản quét thành cũng lưu bản quét dưới dạng hình ảnh JPEG hoặc tệp PDF. Các định dạng này chỉ giữ lại hình ảnh, không giữ văn bản đã nhận dạng.
* Trên Windows, Quét tài liệu hoạt động với máy ảnh tài liệu, chẳng hạn như PEARL của Freedom Scientific. Mỗi lần nhấn Quét trang tiếp theo sẽ chụp một bức ảnh, và bức ảnh được làm sáng để OCR.

#### Định dạng mới
* Các tệp chữ Braille tiếng Nhật từ BES và các trình soạn thảo tạo ra chúng (`.bes`, `.bet`), được dịch ngược sang kana, kèm các tiêu đề mà người chuyển soạn đã đánh dấu.

#### Chung
* Trên Windows và macOS, hình ảnh được vẽ trong văn bản, bên dưới đoạn văn mà chúng thuộc về.
* Trên macOS, VoiceOver đọc "liên kết" ở các liên kết trong tài liệu và liệt kê chúng trong rotor Liên kết của nó, và nhấp vào một liên kết sẽ đi theo liên kết đó, giống như `Enter`.
* Sách Kindle mua từ Amazon và sách EPUB bị khóa bởi Adobe, Apple hoặc Readium LCP sẽ báo rằng chúng được bảo vệ bằng DRM thay vì báo lỗi như thể chúng bị hỏng.

### Đã thay đổi
* Chế độ xem khi đọc có giao diện mặc định mới: tự động ngắt dòng, phông chữ lớn hơn, tiêu đề in đậm, lề và khoảng cách giữa các đoạn văn.
* Sau khi bạn chọn Không cho một bản cập nhật, Paperback chờ 12 giờ rồi mới hỏi lại, thay vì hỏi mỗi lần khởi động. Hãy chọn 1 giờ, 1 ngày hoặc lần khởi động tiếp theo trong tab Chung của Cài đặt. Kiểm tra cập nhật vẫn luôn kiểm tra.
* iOS: Tùy chọn khác được nhóm lại, Tài liệu gần đây nằm trong Mở sách, Đóng tất cả nằm trong các tab, và Số từ không còn trong menu. Thông tin tài liệu vẫn hiển thị số từ.
* iOS: tốc độ và cao độ giọng nói trong Cài đặt, cùng với tốc độ của thanh đọc, mỗi mục là một điều khiển có thể điều chỉnh đối với VoiceOver, và thanh trượt tiến trình chỉ đọc phần trăm.
* Linux: phần thiết lập hỏi các câu hỏi giống như trình cài đặt Windows, Paperback hiển thị trong Mở bằng cho mọi định dạng mà ứng dụng đọc được, và các trình quản lý tệp nay nhận biết các tệp Braille, Info, OS/2 và Kindle.

### Đã sửa
* Sách tiếng Trung và tiếng Nhật tính mỗi ký tự và mỗi kana là một từ, nên số từ và thời gian đọc không còn thấp hơn thực tế quá nhiều.
* Tệp zip chứa các phần của sách nói được tạo trên Mac không còn liệt kê các tệp ẩn của Mac như các bản nhạc, và mở nhanh hơn nhiều.
* iOS: các đoạn văn dài được đọc đến hết trên iOS 27.2, thay vì bỏ qua để chuyển sang đoạn văn tiếp theo.
* iOS: màn hình khóa hiển thị bạn đang nghe đến đâu trong sách nói và tổng thời lượng của sách.
* iOS: những cuốn sách được mở lại khi khởi động hiển thị là đang mở trong Tài liệu gần đây, mỗi cuốn sách chỉ được liệt kê một lần, và sách nằm trong thư mục riêng của Paperback được tìm thấy lại sau khi cài đặt lại.
* Linux: khoảng cách dòng và đoạn văn hoạt động bình thường.

## Phiên bản 1.2

### Được thêm

#### Quét
* Tệp > Quét tài liệu quét giấy từ máy quét phẳng hoặc máy quét có khay nạp tài liệu, một mặt hoặc cả hai mặt, thông qua hỗ trợ quét riêng của hệ thống, bao gồm cả máy quét mạng. Paperback thông báo to từng bước, đọc mỗi trang bằng OCR ngay khi trang đến, xoay các trang bị đưa vào ngược hoặc nghiêng, và mở bản quét dưới dạng một tài liệu mà bạn có thể đọc, tìm kiếm và xuất.
* Rescan thay thế một trang bị lỗi, các mặt trống có thể được loại bỏ khỏi các bản quét hai mặt, và Save Scan As giữ lại bản quét, với văn bản của nó, nơi bạn chọn. Một bản quét bị gián đoạn do sự cố được khôi phục lên đến trang hoàn chỉnh cuối cùng của nó.

#### Đọc to
* Đọc bất kỳ tài liệu nào to lên, với các giọng OneCore hoặc SAPI 5 trên Windows và các giọng của hệ thống trên macOS. `Ctrl+Space` bắt đầu và dừng đọc, các phím seek bỏ qua các đoạn, và các phím tốc độ và âm lượng hoạt động giống như đối với sách nói.
* Chọn giọng, tốc độ, cao độ và tạm dừng giữa các đoạn trong tab Âm Thanh của Cài đặt, thử chúng bằng nút mẫu và gán một giọng riêng cho một cuốn sách.
* Đọc bắt đầu từ dấu nháy, bắt đầu lại bất cứ nơi nào bạn di chuyển nó, và di chuyển dấu nháy đến từng từ khi nó được phát âm.
* Từ điển phát âm, từ tab Âm Thanh của Cài đặt, thay đổi cách các từ được đọc to: mỗi quy tắc thay thế một từ hoặc một mẫu, có thể khớp toàn bộ từ hoặc là biểu thức chính quy, và có thể được bật hoặc tắt.

#### Braille
* Các tệp Braille Ready (`.brf`) và sách PEF mở được dịch ngược thành chữ in, bằng mã braille bạn chọn trong Cài đặt.
* Các sách eBraille (`.ebrl`) mở ở chế độ in khi chúng có, nếu không được dịch ngược bằng mã braille mà chúng chỉ định.
* Các sách braille NLS BARD từ zip hoặc `.bopf` của nó mở dưới dạng một cuốn sách của tất cả các tập của chúng, bằng mã braille mà tên gói của chúng chỉ định.
* Để đọc các sách braille trên màn hình braille, một cài đặt trong tab Tài liệu của Cài đặt giữ chúng ở chế độ braille, dưới dạng braille Unicode, để trình đọc màn hình hiển thị braille của người phiên dịch thay vì dịch chữ in ngược thành braille. `pb --keep-braille` làm điều tương tự.
* Các tệp Braille được viết bằng ASCII braille của quốc gia khác, chẳng hạn như Na Uy, Đan Mạch, Pháp, Tây Ban Nha, Slovakia, Séc hoặc Hungary, được nhận dạng.

#### Scribe for Documents
* Chuyển đổi tài liệu bằng Scribe for Documents của Pneuma Solutions, trên Windows và macOS, từ Dịch vụ > Scribe > Chuyển đổi tài liệu, và bắt đầu đọc trong khi các trang đến. Một bản chuyển đổi của tài liệu đang mở sẽ xuất hiện trong tab của nó.
* Đăng nhập vào Scribe trên tab Scribe của Cài đặt, nơi bạn cũng có thể xem số trang còn lại và đặt giá trị mặc định chuyển đổi của tài khoản của bạn.
* Dịch vụ > Scribe > Tài liệu của tôi mở lại các bản chuyển đổi trước đó của bạn, hoặc di chuyển chúng vào thùng rác.

#### Các định dạng mới
* Tài liệu XPS và OpenXPS.
* Lưu trữ RAR và truyện tranh RAR (`.cbr`).
* Sách hướng dẫn GNU Info, nén gzip hoặc tách, với menu, tham chiếu chéo và chỉ mục của chúng.
* Tệp trợ giúp và sách OS/2 (`.inf`, `.hlp`), với hình ảnh và liên kết của chúng.
* Sách PalmDOC.
* Trang `.shtml` và sách EPUB không được nén, được mở bằng `.opf` của chúng.
* Một zip của các phần MP3 hoặc M4B được mở dưới dạng một audiobook.
* Tệp trợ giúp Qt (`.qch`), tài liệu mà Qt Assistant và Qt Creator đọc, chẳng hạn như của chính Qt và CMake.
* Sách QRead (`.qrd`), các bản sao mà QRead đã lưu của từng sách mà nó mở, được mở tại vị trí QRead dừng lần đầu tiên.

#### Audio Books
* Chuyển đến Thời điểm (`Ctrl+J`) nhảy tới một thời gian, chẳng hạn như `1:23:45` hoặc `+5:00`.
* `=` cũng cho biết bạn đã đọc bao xa vào trong cuốn sách và nó chạy bao lâu, và `Shift+=` nói điều tương tự cho chương, cũng có trong menu Âm Thanh dưới dạng Announce Chapter Time.
* Đi đến Phần Trăm phát từ điểm đó, không phải từ đầu chương mà nó nằm trong đó.
* Các nút phát, tạm dừng và bỏ qua trên tai nghe điều khiển cuốn sách, và phát lại chuyển sang thiết bị đầu ra mặc định mới khi nó thay đổi.

#### Chung
* Báo cáo sự cố, trong menu Trợ giúp, gửi một báo cáo về những gì đã xảy ra sai, và được cung cấp vào lần tiếp theo sau khi Paperback đóng bất ngờ.
* `Shift+=` trong một cuốn sách văn bản cho biết bạn đã đi được bao xa trong chương và còn lại bao nhiêu từ.
* Hình ảnh có mô tả trống trong sách EPUB và HTML sẽ hiển thị khi chúng đủ lớn để là nội dung, chẳng hạn như các bức thư và hình vẽ được quét.
* Công Thức bên trong liên kết và ô bảng có thể được điều hướng đến.
* Xuất HTML giữ lại các trích dẫn khối, hình, danh sách định nghĩa, aside, ngắt dòng, chỉ số trên và chỉ số dưới.
* Trên Windows, trình đọc màn hình nói "link" trên các liên kết trong tài liệu khi bạn đọc, và nhấp vào một liên kết sẽ theo nó, cũng như `Enter` làm.
* Một cài đặt bố cục trang cho các tệp PDF được đọc không theo thứ tự, trong tab Tài liệu của Cài đặt và cho một tài liệu trong Xem > Bố Cục Trang: theo cột sẽ tìm các cột từ nơi văn bản nằm thay vì tuân theo tài liệu, và có thể giữ mọi dòng riêng biệt. Nó thay thế cài đặt giữ các dòng riêng biệt. `pb --layout` làm như vậy.

#### iOS và Android
* Chuyển đến có chế độ Thời gian cho sách âm thanh, với `Cmd+J` trên bàn phím iPad, và màn hình phát hiện cho biết bạn đã đi được bao xa và cuốn sách kéo dài bao lâu.
* Mỗi cuốn sách ghi nhớ đơn vị điều hướng của nó.
* Đóng tất cả, trong menu Tùy chọn khác, đóng mọi tài liệu đang mở.
* Dấu trang và ghi chú, từ một nút trong thanh trên cùng của trình đọc: giữ nó hoặc sử dụng các hành động của trình đọc màn hình để thêm ghi chú hoặc mở danh sách Dấu trang. Chúng là những dấu trang giống như máy tính để bàn giữ, vì vậy chúng di chuyển trong các tệp `.paperback`, và các phím dấu trang của máy tính để bàn hoạt động với bàn phím.
* Nhấn vào tiến độ dưới thanh đọc to sẽ chuyển nó sang chương: tên, phần trăm và từ còn lại, hoặc thời gian của nó trong sách âm thanh.
* Cài đặt bố cục trang cho các PDF được đọc ngoài thứ tự nằm trong Cài đặt và trong menu Các tùy chọn khác cho một tài liệu PDF hoặc XPS.
* Android có từ điển phát âm, trong Cài đặt, và cả hai ứng dụng hiện đều đọc các quy tắc của chúng chính xác như máy tính để bàn. Quy tắc được lưu trên iOS được chuyển qua lần đầu tiên nó mở.

#### pb
* pb nhanh hơn hai đến bốn lần so với hầu hết các định dạng văn bản, và chuyển đổi nhiều tài liệu cùng một lúc theo số lượng bộ xử lý hoặc theo số lượng mà `--jobs` chỉ định.
* `--braille-table` chọn mã của một cuốn sách braille, `--list-braille-tables` liệt kê các mã, và `--version` cho biết phiên bản pb nào.

### Changed
* Settings is split into six tabs, one for each kind of setting.
* PDFs, big CHM references, and MOBI books open faster.
* The Windows installer asks about less: Paperback shows in Open with for every format it reads, and setup only offers to make it the default app for EPUB books and PDFs. The Start Menu shortcut is now on by default.
* The Windows installer opens in your Windows display language when Paperback is translated into it, and asks which language to use when it isn't.

### Đã sửa

#### Chung
* Các phím tắt dấu câu hoạt động trên mọi bố cục bàn phím, được so khớp theo vị trí của phím trên bàn phím US.
* Paperback không còn treo khi một phím tắt có `Shift` và dấu câu mở Cài đặt, khi một tệp không thể đọc được mở từ dòng lệnh, hoặc khi kết quả OCR, tệp từ bản sao khác hoặc bộ hẹn giờ chế độ ngủ đến khi một hộp thoại đang mở.
* Các tài liệu HTML và XML lồng sâu rất sâu không còn gây sự cố.
* Cấu hình không tải được được giữ dưới dạng tệp `.bad` thay vì bị ghi đè, và việc lưu không còn để lại nó viết một nửa.
* Tệp > Thoát lưu kích thước cửa sổ và tab mở, và loại bỏ biểu tượng khay.
* Paperback ẩn trong khay không còn giữ bận một lõi bộ xử lý, và các hộp thoại đã đóng không còn tồn tại trong bộ nhớ.
* Mở nhiều tệp trong khi Paperback đang chạy sẽ mở tất cả chúng.
* Tiêu đề tài liệu được thông báo khi nó mở mà không có hộp thoại nào đóng lại trước.
* Số chương của mục mục lục được thông báo cùng với tiêu đề của nó.
* Trên macOS và Linux, một tài liệu quá dài để tải cùng một lúc không còn chạy trước đến cuối của nó và lưu đó dưới dạng vị trí đọc.
* Trên macOS, phát lại chuyển sang thiết bị đầu ra mặc định mới, chẳng hạn như khi rút tai nghe, thay vì im lặng cho đến khi Paperback khởi động lại.
* Trên macOS, VoiceOver đọc các điều khiển của mỗi nhóm Cài đặt bên trong nhóm đó, đặt tên cho các trường số như Reading speed theo nhãn của chúng, và không còn đọc tên của danh sách thả xuống hai lần.

#### Tài liệu
* Các trang sử dụng bảng cho bố cục của chúng được đọc dưới dạng văn bản, vì vậy Tìm, `Enter` và Tiêu đề mục hoạt động trong chúng.
* Danh sách từ khởi động lại việc đánh số của chúng sẽ đánh số giống nhau mỗi lần, từ giá trị khởi động lại của chúng.
* Các hàng bảng OpenDocument bên trong các hàng tiêu đề và nhóm hàng không còn bị loại bỏ.
* Danh sách lồng nhau trong các cuốn sách DTBook giữ lại mức độ của chúng.
* Các tệp MOBI bị hỏng không còn gây sự cố.
* Một trang man page chuyển hướng đến một trang không được cài đặt sẽ cho biết trang nào.
* Các tệp văn bản trong mã trang Trung Âu hoặc mã quốc gia khác, và các tệp văn bản DOS, mở bằng các ký tự đúng thay vì các ký hiệu bên trong các từ.
* Mục mục lục có neo của nó rơi vào dòng tiêu đề của nó, chẳng hạn như sau một drop cap, hạ cánh ở đầu dòng đó, và tiêu đề của nó được đọc khi dòng được viết.
* Xuất Markdown không còn ghi các dấu in đậm hoặc in nghiêng trống.

#### iOS và Android
* iOS: đọc to không còn dừng lại sau đoạn văn đầu tiên trên iOS 27.3.
* iOS: đóng một cuốn sách đã tải xuống sẽ giữ nó ở trạng thái đóng.
* Android: các liên kết, hình ảnh và bảng không còn được đặt sai lệch sau một emoji trên cùng một dòng.
* Gỡ bỏ một tài liệu đang mở từ Tài liệu gần đây sẽ đóng nó, giống như trên Windows.
* iOS: VoiceOver không còn cung cấp Gỡ bỏ hai lần trong Tài liệu gần đây, và Kích thước văn bản và Tạm dừng Đoạn văn trong Cài đặt mỗi cái là một điều khiển có thể điều chỉnh.

#### Linux
* Bản dựng Linux chạy trên Ubuntu 24.04 và các hệ thống khác có glibc của nó, một lần nữa.
* Một tệp được gửi đến bản sao đang chạy sẽ được mở ngay lập tức.

## Phiên bản 1.1

### Được thêm

#### Chung
* Một bản dịch tiếng Hungary và hướng dẫn người dùng.
* Mở một tài liệu từ một liên kết, trên mọi nền tảng. `F5` tải xuống lại.
* `F5` tải lại tài liệu.
* `Ctrl+1` đến `Ctrl+9` nhảy đến chín tài liệu đang mở đầu tiên của bạn.
* `Ctrl+Tab` và `Ctrl+Shift+Tab` chuyển đổi tài liệu trên macOS và Linux.
* Hộp thoại Mở và Tất cả tài liệu mở mọi tài liệu bạn chọn, mỗi tài liệu trong tab riêng của nó.
* Lưu một hình ảnh từ menu ngữ cảnh.
* Xuất dấu trang và ghi chú dưới dạng văn bản hoặc HTML.
* Cài đặt cho mức độ nhật ký và cho dù Tìm kiếm có chọn kết quả khớp của nó hay không.
* Phím nóng cửa sổ có thể là bất kỳ phím nào, được đặt trên tab Toàn hệ thống mới của Tùy chỉnh Phím tắt.
* Sao chép cho biết nó đã sao chép bao nhiêu, và văn bản vẫn ở lại trên bộ nhớ tạm sau khi Paperback đóng.
* Mọi mục menu đều có khóa truy cập riêng trong mọi ngôn ngữ.
* Một tệp zip không thể đọc được được mở dưới dạng danh sách các tài liệu bên trong.

#### Định Dạng Mới
* Word cho Windows 1 và 2, Word cho DOS, Word cho Mac 4 và 5, và các phiên bản Unicode của Word 6 và 95.
* PowerPoint 95.
* Zipped FictionBook (`.fb2.zip`).
* Sách DAISY 3 chỉ là DTBook trong một zip hoặc chỉ là âm thanh.

#### OCR
* OCR trên Linux, thông qua Tesseract.
* Recognize Current Page (`Ctrl+Shift+R`) đọc lại trang hiện tại, ngay cả khi nó đã có văn bản.
* `Enter` trên một hình ảnh sẽ đọc văn bản của nó.
* Văn bản được nhận dạng tuân theo bố cục trang và được lưu nhớ, do đó tài liệu được quét mở với văn bản của nó.
* Batch OCR có thể làm lại các trang có văn bản, đọc nhiều trang cùng một lúc, và dừng lại khi bạn đóng tài liệu.

#### Sách Âm thanh
* Tốc độ lên tới 4x ở mọi nơi, được lưu giữ trong các phiên làm việc.
* Điều khiển âm lượng.

#### Tài liệu PDF
* Một công cụ PDF mới: nhanh hơn, sử dụng mọi lõi CPU và không cần thư viện pdfium.
* Tiêu đề mục được tìm thấy trong các trang không được gắn thẻ, và những tiêu đề tốt hơn.
* Một cài đặt để giữ các đầu trang và chân trang lặp lại.

#### Các Tài liệu Khác
* Word: danh sách được đánh số và có dấu đầu dòng, chú thích cuối trang, ghi chú cuối tài liệu, nhận xét, văn bản thay thế cho hình ảnh, điều hướng danh sách và các trang của Word.
* OpenDocument: chú thích cuối trang và nhận xét sau văn bản.
* Tiêu đề và tác giả từ siêu dữ liệu của tài liệu trong Word, PowerPoint, OpenDocument, RTF, Markdown và reStructuredText.
* Comics: tiêu đề, tác giả, loại trang và dấu trang từ ComicInfo.xml.
* FB2: tiêu đề, mục lục và các dòng thơ riêng biệt.
* Hình ảnh trong sách MOBI, KF8 và DAISY được nén có thể được lưu và đọc bằng OCR.
* Toán học được phân định bằng dấu đô la trong Markdown.
* Các chỉ thị Sphinx trong reStructuredText.
* Hình ảnh không có mô tả hiển thị dưới dạng [Image].

#### iOS và Android
* Một hàng Ngôn ngữ trong Cài đặt.
* Thông tin tài liệu hiển thị tiến độ của bạn, số tệp sách âm thanh và thời gian chạy.
* Chế độ văn bản được ghi nhớ.
* Tiếp tục đọc liên tục sau khi Tìm kiếm.
* iOS: chế độ văn bản được xây dựng lại cho VoiceOver. Đọc Tất cả sẽ duyệt qua toàn bộ cuốn sách, các rotors tiếp cận tất cả nó, danh sách và bảng là danh sách và bảng thực, ba ngón tay vuốt lật các trang, và ba ngón tay chạm cho biết trang và phần trăm.
* iOS: một giọng nói, tốc độ và cao độ cho mỗi cuốn sách, từ Speech for This Book.
* iOS: tài liệu được bảo vệ bằng mật khẩu.
* iOS: chia sẻ sách DAISY được nén và sách âm thanh MP3 với Paperback.
* iOS: bộ hẹn giờ ngủ dừng các sách âm thanh.
* iOS: Tiếng Slova và Tiếng Ukraine.
* Android: những thay đổi về tốc độ và cao độ áp dụng cho đoạn văn được đọc và hoạt động với công cụ mặc định của hệ thống.
* Android: chạy trên các thiết bị x86_64.

#### macOS
* Một ứng dụng universal, native trên Intel và Apple silicon.
* pb được đưa vào ứng dụng.

#### pb
* Chuyển đổi theo trang, toàn bộ thư mục, danh sách các tệp (`--files-from`), hoặc một liên kết.

### Changed
* The menu bar is reorganized into eight menus.
* The status bar says "Tiến độ" instead of "Đọc".
* Menu commands announce what they did, instead of being drowned out as the menu closes.
* Updates close Paperback normally and bring it back to the front.
* Huge text files open with a fraction of the memory, and the 4 GB limit is gone.
* MOBI, Word, and HTML conversion, Tìm Tất cả, and Tất cả tài liệu search are faster.
* The Windows executable is 3 MB smaller.

### Đã sửa

#### Chung
* Các phím tắt dấu câu trên bố cục bàn phím cần Shift; Các phím tắt sẽ gắn cờ những cái bố cục của bạn không thể gõ.
* Con trỏ trở lại tài liệu sau `Win+D`.
* Lỗi khi mở Dấu trang cho tài liệu mới, trong Tìm Tất cả, và trên một số tệp MOBI bị hỏng.
* Regex Find chọn toàn bộ kết quả khớp.
* Thanh trạng thái của sách nói không còn chuyển đổi giữa tiến độ âm thanh và văn bản.
* Số từ bao gồm văn bản được đọc bằng OCR.
* Các trang được quét không còn thông báo hình ảnh của chúng.
* Tùy chọn PATH của trình cài đặt.
* Các bản cập nhật Linux tìm thấy tải xuống của chúng, và một AppImage được cập nhật như một AppImage.
* Dòng bình luận trong tệp Word và OpenDocument được dịch.

#### Tài liệu
* Các tệp Windows Write được mở dưới dạng nhị phân.
* PDF: văn bản lặp lại tại ngắt trang trong PDF được gắn thẻ, các cột thứ hai được đọc trước, mất khoảng trắng và gạch nối cuối dòng, văn bản trong phông chữ Type 3 và nội dung các dấu chấm dẫn.
* RTF: kết thúc dòng CR trần, danh sách có dấu gạch ngang, văn bản trước đoạn đầu tiên, văn bản có dấu và CJK, văn bản bị mất sau dấu gạch chéo đảo, và RTF được lưu dưới dạng `.doc`.
* Các tệp Word và PowerPoint có container bị hư hỏng mà Word vẫn mở được.
* Văn bản Word trong các thay đổi được theo dõi, trường và ô bảng.
* Các liên kết PowerPoint, trang chiếu không có văn bản và biểu tượng cảm xúc.
* `<` và `&` trong ô bảng Word, PowerPoint và OpenDocument.
* Các tệp OpenDocument được bảo vệ bằng mật khẩu từ LibreOffice hiện tại.
* Các tệp CHM theo trang mã của chúng, cũng như các tệp HTML và DAISY theo mã hóa được khai báo.
* Các cuốn sách DAISY được nén có tham chiếu sử dụng chữ hoa thường sai và các cuốn sách DAISY 2.02 chỉ đọc cụm từ đầu tiên của một phần.
* Các trang hướng dẫn chuyển hướng bằng `.so`.
* Phần đầu Markdown được đọc dưới dạng văn bản.

#### macOS
* Điều hướng đầu dòng, kích hoạt bàn phím và thông báo sao chép.
* Lệnh menu ngữ cảnh của VoiceOver mở menu riêng của Paperback.
* Các phím tắt menu không còn được thông báo qua những gì chúng thực hiện.

#### iOS và Android
* iOS: quá trình khởi chạy không còn bị giết trong khi khôi phục sách lớn.
* iOS: mở lại trên tab bạn đang đọc, đóng tab không còn đọc sách trước đó, và Tài liệu gần đây giữ thứ tự của chúng.
* iOS: sách âm thanh không còn được trích xuất lại ở mỗi lần khởi chạy.
* iOS: quy tắc regex từ điển phát biểu nhận `\1`.
* Android: đọc to từ các tài liệu được bảo vệ bằng Mật khẩu.
* Android: Trước đó ở đầu không còn đọc lại đoạn đầu tiên, và chế độ văn bản không còn cuộn bắt.
* Android: sử dụng pin ít hơn khi đọc và tạm dừng.

## Phiên bản 1.0

1.0 là bản phát hành đầu tiên trên cả năm nền tảng: Windows, macOS, Linux, iOS và Android, với các ứng dụng iOS và Android có trên App Store và Google Play.

### Được thêm

#### Chung
* Hỗ trợ Linux, như một AppImage hoặc tar.gz, với tích hợp desktop để các tài liệu mở từ trình quản lý tệp của bạn.
* Đánh dấu đầu của một lựa chọn bằng `Alt+F9`, sao chép mọi thứ từ đó đến nơi bạn đã tới bằng `Alt+F10`, và quay lại dấu bằng `Alt+Shift+F9`, để sao chép một khoảng văn bản dài mà không cần phải dùng shift-arrow qua nó. Cả ba đều nằm trong Công Cụ > Chọn và sao chép.
* Phím tắt `=` bây giờ công bố cả trang và phần trăm, ví dụ "15%, trang 30", và vẫn giữ nguyên như trước đối với các tài liệu không có số trang.
* Hộp Giới thiệu bây giờ hiển thị giấy phép của Paperback và mọi nhà dịch.
* Một bản dịch sang tiếng Ukraine.

#### Định dạng mới
* Comic book archives (`.cbz`).
* M4B audiobooks, chia thành các chương của chúng.
* Manual pages, cả `man` và BSD `mdoc`, nén gzip hoặc không.
* MP3 audiobooks, chia thành các chương khi tệp có chúng.
* reStructuredText documents.
* Windows Write (`.wri`) files.
* WinHelp (`.hlp`) files.
* Word 6 và Word 95 documents.

#### OCR
* Các trang PDF được quét có thể được nhận dạng bằng OCR được tích hợp sẵn trong Windows và macOS. Nhấn `Enter` trên một trang được quét để nhận dạng nó, hoặc sử dụng Hàng loạt OCR (`Ctrl+Shift+O`) cho một loạt trang.

#### Điều hướng
* Các công thức MathML trong EPUB và HTML được hiển thị dưới dạng AsciiMath bằng MathCAT. Sử dụng `M` hoặc `Shift+M` để điều hướng các công thức, sau đó nhấn `Enter` hoặc `Space` để mở MathML ban đầu trong Chế độ xem Công thức.
* Nút Tìm Tất cả trong hộp thoại Tìm, liệt kê mọi dòng có kết quả khớp để bạn có thể nhảy thẳng đến dòng bạn muốn.
* Các chế độ xem Bảng, Danh sách và Trang trong danh sách phần tử (`F7`).
* Chuyển đến dòng, Chuyển đến trang và Chuyển đến phần trăm hiện nhận `+n` và `-n` để di chuyển tương đối so với vị trí bạn đang ở.
* Các sách EPUB, MOBI và CHM không có tiêu đề riêng hiện có điều hướng theo tiêu đề từ mục lục của chúng.
* Các sách KF8 (AZW3) hiện hỗ trợ điều hướng phần.
* Các trang EPUB chỉ có hình ảnh hiện hiển thị một dòng cho nó, để bạn có thể đáp ứng chúng thay vì bỏ qua chúng.

#### Sách Âm thanh
* Các điều khiển tốc độ phát lại, từ nửa tốc độ đến ba lần nhanh hơn. Sử dụng `Ctrl+Shift+.` và `Ctrl+Shift+,`, hoặc menu Công Cụ.
* Dấu trang và ghi chú trong sách chỉ âm thanh giờ đây ghi nhớ thời điểm chính xác bạn đặt chúng.
* Vị trí tiếp theo và trước đó (`Alt+Left` và `Alt+Right`) giờ đây hoạt động trong sách âm thanh.
* Tiến độ thông qua sách âm thanh giờ đây được đo bằng bản ghi của nó, do đó Đi đến Phần Trăm và thanh trạng thái phù hợp với mức độ tiến triển thực tế của bạn.

#### Tài liệu gần đây
* A Clear Recent Documents item in the Recent Documents submenu.

#### Tài liệu PDF
* Một cài đặt để giữ mỗi dòng của PDF riêng biệt, thay vì nối chúng thành các đoạn văn.
* Hình ảnh và hình vẽ trong PDF hiện được thông báo.
* PDF mang theo cấu trúc đọc nhưng không gắn thẻ cho bất kỳ hình ảnh nào của chúng sẽ thông báo những hình ảnh đó, thay vì loại trừ chúng khỏi sách hoàn toàn.

#### Chế độ xem web
* Giờ đây có thể mở bất kỳ tài liệu nào trong Web View, không chỉ EPUB, HTML và Markdown.

#### Khả năng đọc
* Tiêu đề mục hiện được vẽ với kích thước phù hợp với mức độ của chúng, và Hình ảnh và Bảng được tách biệt khỏi văn bản xung quanh chúng.

#### pb
* `pb --list-formats` liệt kê mọi định dạng mà pb có thể đọc.
* pb bây giờ cho biết tệp nào nó không thể đọc được và tại sao.

### Đã sửa

#### Chung
* Một cuốn sách được mở lại khi khởi động hiện nay sẽ đọc ngay lập tức, thay vì im lặng cho đến khi nó được đóng và mở lại.
* Một tài liệu có tệp đã mất có thể bị xóa khỏi Tất cả tài liệu, thay vì ở lại trong danh sách cho dù bạn xác nhận bao nhiêu lần.
* Sửa lỗi khi đóng Paperback.
* Đóng Paperback hiện nay sẽ ẩn cửa sổ ngay lập tức, thay vì để nó ở trên màn hình trong khi nó lưu.
* Các cuốn sách lớn với định dạng ít ỏi hiện nay mở trong khoảng một nửa thời gian.
* Các thông báo được chọn từ menu, chẳng hạn như "Tài liệu này không có âm thanh", không còn bị cắt ngắn bởi trình đọc màn hình trước khi bạn nghe.
* Mở một tài liệu không còn để Mở lại tài liệu được đóng cuối cùng được bật khi không có gì để mở lại.
* Paperback không còn tiếp tục thử lại các tài liệu trong danh sách gần đây của bạn đã mất, và giới hạn số lượng tài liệu gần đây nó lưu trữ.
* Tệp cài đặt INI cũ hiện nay sẽ bị xóa sau khi nó được chuyển sang định dạng mới.
* Tiêu đề của các hộp thoại phông chữ và màu sắc, và menu Xuất dưới dạng trong tiếng Việt, hiện nay được dịch.
* Cập nhật hiện nay sẽ đưa cửa sổ được khởi chạy lại vào phía trước, thay vì để nó phía sau mọi cửa sổ khác trong Alt+Tab.
* Tự động ngắt dòng hiện nay được áp dụng ngay lập tức trên các tài liệu lớn, thay vì tải lại toàn bộ nó.

#### Điều hướng
* `Alt+Left` bây giờ quay lại vị trí bạn vừa nhảy đến, thay vì đi đến vị trí cũ hơn.
* Âm thanh Dấu trang bây giờ chỉ phát khi bạn di chuyển qua một dấu trang, không phải khi bạn hạ cánh trên dòng mà nó nằm trên.
* Đóng mục lục, danh sách phần tử và các hộp thoại Chuyển đến giờ đây đưa bạn thẳng đến dòng bạn đến, thay vì để bạn phải nghe trình đọc màn hình đọc lại cửa sổ.
* Chuyển đến dòng, Chuyển đến trang và Chuyển đến phần trăm giờ đây từ chối các số nằm ngoài tài liệu thay vì lặng lẽ chuyển đến nơi khác.
* NVDA không còn cắt ngắn thông báo khi tài liệu không có trang.
* Nhấn OK trong mục lục mà không di chuyển bây giờ sẽ chuyển đến mục nhập đã được chọn.
* Mục lục, danh sách phần tử và danh sách dấu trang không còn bị chậm hoặc treo trên các sách có hàng nghìn mục.
* Mũi tên Lên và Xuống bây giờ ghi nhớ cột của chúng cho mỗi tài liệu, thay vì mang theo khi bạn chuyển đổi tab.

#### Sách nói
* Phát âm thanh hiện sử dụng `Control+Space` trên macOS, vì `Command+Space` thuộc về Spotlight.

#### Tài liệu PDF
* Đã sửa tệp PDF được xuất từ Apple Pages đọc dưới dạng văn bản thuần túy, không có các tiêu đề và danh sách mà chúng được viết.
* Đã sửa các đoạn và tiêu đề PDF bị tách ở mỗi dòng, và các từ bị tách rời ở những khoảng trắng.
* Đã sửa các tiêu đề PDF được đánh số chạy liên tục thành một tiêu đề.
* Đã sửa tệp PDF có cây cấu trúc dẫn đến không có văn bản mở ra trống.
* Các dòng được đặt trong phông chữ monospaced, như mã, không còn được gộp vào các đoạn.
* Các đầu trang và chân trang không còn được đọc to trên mỗi trang của các tệp PDF không được gắn thẻ.
* Các tệp PDF gắn thẻ đầu trang và chân trang của chúng dưới dạng văn bản thông thường không còn lặp lại tiêu đề và số trang giữa hai đoạn trên mỗi trang.
* Các tệp PDF hiện hiển thị tiêu đề thực tế của chúng, thay vì tên tệp.

#### Sách MOBI/AZW3
* Các sách MOBI lớn không còn hết bộ nhớ và không còn bị cắt ngắn sau 20 MB.
* Các sách MOBI và AZW3 bây giờ mở nhanh hơn nhiều.
* Đã sửa lỗi sách MOBI mất danh sách chương của chúng.
* Đã sửa lỗi văn bản bị lỗi khi các sách MOBI chuyển từ bản ghi này sang bản ghi khác.

#### Chế độ xem web
* Chế độ xem web không còn tải toàn bộ một cuốn sách khổng lồ cùng một lúc.
* Chế độ xem web hiện hiển thị các tài liệu hoàn chỉnh khi trình đọc hiển thị chúng hoàn chỉnh, thay vì chỉ hiển thị một phần của chúng.

#### Các định dạng khác
* Các sách FictionBook (.fb2) được viết bằng windows-1251, là hầu hết chúng, bây giờ mở thay vì không thể đọc được.
* Các sách FictionBook sử dụng một namespace hoặc một thực thể HTML mà chúng không bao giờ khai báo bây giờ mở, thay vì bị từ chối là bị hỏng.
* Các sách trong các bảng mã cũ bây giờ mở nhanh hơn nhiều.
* Đã khắc phục một số tệp văn bản tiếng Trung mở dưới dạng văn bản lộn xộn.
* Các tệp OpenDocument được bảo vệ bằng mật khẩu bây giờ yêu cầu mật khẩu của chúng, thay vì được báo cáo là bị hỏng.
* Các tệp PowerPoint cũ được bảo vệ bằng mật khẩu bây giờ mở, và các slide PowerPoint cũ không còn mất văn bản của chúng.
* Các tệp văn bản thuần túy được lưu với phần mở rộng `.rtf` bây giờ mở dưới dạng văn bản, thay vì bị lỗi.
* Các từ điều khiển RTF không còn hiển thị dưới dạng văn bản.

### iOS và Android

Các ứng dụng iOS và Android mở mọi định dạng mà máy tính để bàn hỗ trợ, và bao gồm:

* Đọc to, với giọng nói, tốc độ và cao độ do bạn chọn; một điều khiển tốc độ đọc ngay trên thanh đọc; và một khoảng tạm dừng tùy chọn giữa các đoạn văn.
* Phát sách nói DAISY, M4B và MP3, tiếp tục chạy ở chế độ nền và từ màn hình khóa.
* Điều hướng theo tiêu đề mục, trang, liên kết, bảng, danh sách và nhiều hơn nữa từ thanh đọc, cùng với mục lục và Tìm.
* Bộ hẹn giờ ngủ, đếm từ và xuất tài liệu, cộng với từ điển phát biểu trên iOS. Trên iOS, xuất đi qua bảng chia sẻ, để một cuốn sách có thể đi đến ứng dụng khác hoặc đến Tệp, ở định dạng khác hoặc chính xác như nó là.
* Kích thước văn bản, khoảng cách và các tùy chọn văn bản độ tương phản cao.
* Các phím tắt bàn phím phù hợp với máy tính để bàn.

## Phiên bản 0.9.2
* Sách nói không còn khiến trình đọc màn hình của bạn đọc ra một loạt khoảng trắng khi bạn tập trung vào trường văn bản.
* Sách nói hiện nay đặt tên cho tệp khi bạn bước qua chúng theo từng phần.
* Sách nói hiện nay báo cáo độ dài thực tế của chúng, thay vì tuyên bố mỗi tệp trong chúng chạy trong 24 giờ.
* Đóng Chế độ xem web bằng Escape không còn hiển thị cảnh báo gỡ lỗi sau khi bạn đã theo một liên kết bên trong nó.
* Sao chép sau Chọn Tất cả hiện nay cung cấp cho bạn toàn bộ tài liệu, thay vì chỉ phần của nó hiện được tải.
* Tìm kiếm hiện nay cắt thẳng đến dòng mà nó tìm thấy, thay vì khiến bạn phải nghe trình đọc màn hình đọc lại cửa sổ khi tập trung quay trở lại sách.
* Đã sửa các tệp EPUB mang một khối ZIP64 lạc lõng từ chối mở với "Invalid local file header".
* Đã sửa các tài liệu dài đi lùi về điểm bắt đầu của chúng trong khi trình đọc màn hình đọc liên tục qua chúng.
* Các liên kết trong WebView hiện nay đưa bạn đến phần mà chúng chỉ đến, thay vì không thành công với "File not found".
* Thông báo tự động "Document reloaded" không còn làm gián đoạn trình đọc màn hình của bạn ở giữa câu, thay vào đó chờ đợi để nó hoàn thành những gì nó đang nói.
* Tab Chung của hộp thoại Cài đặt hiện nay tab qua các tùy chọn của nó theo thứ tự chúng xuất hiện trên màn hình, với kênh cập nhật trực tiếp sau tùy chọn kiểm tra cập nhật.
* Windows sẽ luôn hiển thị "Paperback" trong menu Mở bằng, thay vì dòng tag đầy đủ của chương trình.
* Số từ và Thông tin tài liệu hiện nay cho thấy có bao nhiêu tệp mà một cuốn sách nói chứa, và nó chạy bao lâu tổng cộng.

## Version 0.9.1
* Bookmark and note sounds now play on macOS.
* DAISY books now play their audio on macOS, rather than opening and tracking their timeline in silence.
* Đã sửa lỗi dấu ngoặc kép cong, dấu gạch ngang dài và các ký tự tương tự biến mất khỏi tài liệu RTF, khiến các từ xung quanh dính liền vào nhau.
* Fixed RTF pictures leaking their raw data into the document as garbled text.
* Fixed the **Tài liệu gần đây** submenu keeping stale entries until something else happened to rebuild it.
* Keyboard accelerators are back in every translation, so Russian's menus have keyboard access again.
* Large CHM documents now open up to seven times faster.
* Opened documents are now registered with Windows, so they show up in the taskbar jump list and the Start menu's recent list.
* **Tùy chọn** has been renamed to **Cài đặt**, matching the mobile apps and, on macOS, the platform convention.
* Paperback now remembers its window position, size, and maximized state between runs.
* Plural forms are now translated, so messages that count things read properly in languages that need more than one form.
* Selecting a DAISY book's ncc.html now opens the complete audio book instead of just its text.
* The **Tùy chỉnh Phím tắt** dialog's action names can now be translated.
* The document title now comes first in the title bar, so open books can be told apart in the taskbar and Alt+Tab.
* The update dialog is now translated.

## Phiên bản 0.9.0

### Được thêm

#### Chung
* Một công cụ CLI, gọi là pb, để nhanh chóng chuyển đổi bất kỳ định dạng được Paperback hỗ trợ sang HTML, Markdown hoặc văn bản thuần túy.
* Một tùy chọn để tải lại các tài liệu đã được sửa đổi bởi các chương trình khác trên đĩa.
* Một tùy chọn Xem Mã Nguồn để mở mã nguồn của tài liệu trong một tab mới, hữu ích để chỉnh sửa Markdown chẳng hạn.
* Văn bản tài liệu hiện được phân trang, có nghĩa là bạn có thể tải các sách có hàng chục triệu từ chỉ trong vài giây. Vui lòng báo cáo bất kỳ điều lạ được tìm thấy với tính năng này.

#### Hỗ trợ Nền tảng
* Hỗ trợ Windows ARM64!
* Hỗ trợ macOS gốc!
* Một bật tắt toàn màn hình.

#### Hộp thoại Tất cả tài liệu
* Nút định vị để định vị các sách bị mất vừa thay đổi đường dẫn của chúng.
* Bộ lọc trạng thái và thanh trạng thái, cho phép bạn lọc theo trạng thái tài liệu và xem có bao nhiêu tài liệu được hiển thị và chọn.
* Phím tắt `Ctrl+Shift+A` để bỏ chọn tất cả tài liệu.

#### Các tùy chọn và Khả năng đọc
* Một tab Khả năng đọc, với các tùy chọn sau:
    * Tự động ngắt dòng (được chuyển từ Chung);
    * Hiển thị bảng inline (mới trong bản phát hành này, xem bên dưới);
    * Phông chữ;
    * Màu nền;
    * Khoảng cách dòng;
    * Khoảng cách đoạn văn;
    * Khoảng cách chữ cái;
    * Căn chỉnh văn bản.
* Một mục menu Tự động ngắt dòng và phím tắt tương ứng.
* Một công tắc để xác định cách bạn muốn bảng được hiển thị, và thống nhất cách bảng được hiển thị trên các tài liệu.

#### Điều hướng
* Hỗ trợ điều hướng theo container.
* Một tùy chọn để tự động di chuyển con trỏ đến đầu dòng khi điều hướng giữa các dòng, tương tự như chế độ duyệt trong các trình đọc màn hình.
* Phím tắt equals để công bố phần trăm hiện tại của bạn trong một tài liệu.

#### Dấu trang
* Dấu trang tạm thời: bạn có thể có một dấu trang cho mỗi tài liệu, và chúng được lưu giữ. Sử dụng dấu gạch chéo để đặt một dấu trang và dấu gạch chéo ngược để nhảy đến nó.

#### Số từ
* Thời gian đọc ước tính trong hộp thoại Số từ, cũng như khả năng đặt tốc độ đọc của bạn để làm cho số liệu này thực sự hữu ích.
* Nếu một lựa chọn đang hoạt động khi bạn mở hộp thoại Số từ, số lượng từ bạn đã chọn sẽ được hiển thị.

#### Phím tắt bàn phím
* Khả năng tùy chỉnh từng phím tắt trong ứng dụng thông qua một hộp thoại đơn giản.
* Phím tắt bàn phím có thể cấu hình để khôi phục Paperback từ khay hệ thống.

#### Ngôn ngữ
* Dutch, Finnish, and Polish.

#### Xuất
* Mở rộng mục menu Xuất để cho phép xuất sang HTML và Markdown, ngoài văn bản thuần túy.

#### Updater
* Nút hủy bỏ cho hộp thoại cập nhật đang diễn ra.
* Trình cập nhật hiện xác thực tệp đã tải xuống chưa bị can thiệp.

#### Chế độ xem web
* Chế độ xem web hiện đã được mở ở vị trí đọc hiện tại của bạn.

#### DAISY Books
* Hỗ trợ cho các sách DAISY 2.0.
* Hỗ trợ phát lại âm thanh DAISY 2.02.

#### Audio Books
* Khả năng phát các sách nói, hiện hỗ trợ cả DAISY audio (bao gồm DAISY audio + text) và các tệp zip chứa tệp âm thanh.
* Các phím tắt và mục menu để phát/tạm dừng lời tường thuật, tua nhanh và tua chậm, cũng như điều chỉnh khoảng tua.
* Các tùy chọn để đồng bộ hóa con trỏ đọc với lệnh phát âm thanh, đặt khoảng tua âm thanh và chọn xem việc tua vượt quá cuối chương có tiếp tục vào chương tiếp theo hay không.

#### Tài liệu CHM
* Hỗ trợ danh sách, các mục danh sách, hình vẽ và hình ảnh.

#### PowerPoint
* Các tài liệu PowerPoint hiện hỗ trợ bảng.

### Đã sửa

#### Chung
* Các tài liệu được mã hóa bằng các bảng mã CJK cũ, chẳng hạn như GBK, Big5 và Shift_JIS, sẽ hiển thị đúng cách thay vì dưới dạng các ký tự không rõ.
* "Mở lại cái đóng cuối cùng" đang cố gắng mở lại readme được đóng gói.
* Tab đã chọn của bạn không được lấy nét đúng cách sau khi khởi động lại Paperback.
* Cách xử lý tệp trên ổ đĩa mạng Windows của Paperback: nhấn hiển thị tệp trong thư mục hiện sẽ lấy nét đúng cách tệp trên bộ lưu trữ mạng, và các đường dẫn không còn chứa các ký tự lạ.
* Các tệp .paperback sẽ không còn được tải một cách bắt buộc khi khôi phục tài liệu; thay vào đó, bạn sẽ được yêu cầu xác nhận khi tìm thấy một tệp.
* Mở thư mục chứa hiện sẽ lấy nét tệp đã cho trong trình khám phá.
* Mở readme hiện sẽ tôn trọng ngôn ngữ đã chọn của bạn.
* Giao diện người dùng Paperback sẽ giãn nở đúng cách trên các màn hình có độ phân giải cao.
* Trình đơn hiện sẽ cập nhật đúng cách, và trọng điểm sẽ chuyển đến kiểm soát văn bản khi mở trợ giúp trong Paperback.
* Chuyển sang một phương pháp IPC an toàn hơn nhiều trên Windows.
* Tiêu đề tài liệu hoạt động sẽ hiện được đọc khi chuyển đổi giữa các tab.
* Giảm mức sử dụng bộ nhớ trên các tài liệu lớn bằng cách giảm một nửa kích thước của các bảng chỉ mục ký tự nội bộ.

#### Hộp thoại Tất cả tài liệu
* Phím Escape không đóng các hộp thoại Thông tin tài liệu và Tất cả tài liệu.
* Thanh tiêu đề không cập nhật sau khi đóng tài liệu từ hộp thoại tất cả tài liệu.
* Readme.html sẽ không còn được thêm vào danh sách tất cả tài liệu của bạn khi mở thông qua Shift+F1.
* Xóa tài liệu từ hộp thoại gần đây sẽ đóng thẻ hoạt động của chúng.
* Bộ lọc tìm kiếm của bạn hiện được bảo toàn sau khi xóa tài liệu.

#### Điều hướng
* Điều hướng trang thông báo văn bản dòng không chính xác trong một số tình huống.
* Đi đến Dòng, Đi đến Trang, và Đi đến Phần Trăm đặt con trỏ ở vị trí sai trong các tài liệu lớn.
* Tìm và Tìm tiếp theo không tuân theo cửa sổ tài liệu được tải trong các tài liệu lớn.

#### Dấu trang
* Âm thanh Dấu trang/ghi chú bây giờ sẽ phát độc quyền khi bạn điều hướng trên một từ chứa âm thanh.

#### Khả năng đọc
* Áp dụng Tự động ngắt dòng sẽ đưa bạn đến đầu tài liệu của bạn.

#### Chế độ xem web
* Hộp thoại webview không thể thay đổi kích thước và bật lên với kích thước ban đầu rất nhỏ.
* Hình ảnh giờ đây sẽ hiển thị đúng cách trong webview được nhúng.

#### Updater
* Trình cập nhật hiện đây hiển thị đúng nội dung của các thẻ mã Markdown trong ghi chú phát hành.

#### DAISY Books
* Sách DAISY hiển thị thông tin không chính xác trong thanh trạng thái.
* Tải sách DAISY với các khai báo mã hóa không hợp lệ.

#### Tài liệu RTF
* Phân tích các tài liệu RTF chứa các ký tự không phải Latin.
* Các nhóm RTF `\pict` để dữ liệu hình ảnh nhúng không còn rò rỉ vào văn bản tài liệu.

#### Sách Mobi/AZW3
* Các anchor Filepos trong sách Mobi chia tách các thẻ HTML và đưa rác vào văn bản sách.
* Liên kết trong sách Mobi phiên bản cũ.
* Phân tích cú pháp AZW3 được cải thiện đáng kể.

#### Tài liệu Word
* Các tài liệu Word có tên kiểu dựa trên locale không hiển thị tiêu đề của chúng một cách chính xác.

#### Tài liệu HTML/XHTML
* Các phần tử dl, dt và dd không tạo ra ngắt dòng trong tài liệu XHTML.

#### Tài liệu PDF
* Paperback hiện sẽ quay lại tính năng trích xuất văn bản thuần túy cho các tệp PDF được gắn thẻ sai.
* Các tài liệu PDF chứa ký tự điều khiển trong tiêu đề và/hoặc dấu trang của chúng sẽ không còn làm Paperback bị sập khi mở.

## Phiên bản 0.8.5
* Đã thêm hỗ trợ trang cho sách epub.
* Đã thêm hỗ trợ cho các tài liệu Microsoft Office được mã hóa. Hiện hỗ trợ Word cũ, Word hiện đại và PowerPoint hiện đại, với PowerPoint cũ được lên kế hoạch trong tương lai.
* Đã thêm hỗ trợ cho các tài liệu Microsoft Word cũ!
* Đã thêm hỗ trợ cho các bản trình bày PowerPoint cũ!
* Đã thêm hỗ trợ cho sách mobi và AZW3!
* Đã thêm hỗ trợ cho các tệp PDF được gắn thẻ!
* Đã thêm phím tắt `Ctrl+Q` để thoát ứng dụng.
* Đã thêm hỗ trợ cho các sách được nén từ Bookshare (cả DAISY và Word)!
* Alt text cho các hình ảnh được nhúng bây giờ sẽ được hiển thị đúng cách.
* Các tài liệu CHM bây giờ hỗ trợ đúng cách điều hướng liên kết nội bộ.
* Đã sửa tính năng đi đến trang bị lệch 1.
* Đã sửa phím Escape không hoạt động để đóng hộp thoại mở.
* Đã sửa menu ngữ cảnh của trình đọc không hiển thị khi nhấp chuột phải hoặc phím Applications.
* Đã sửa tài liệu sai đôi khi được lấy tiêu điểm khi mở tài liệu từ dòng lệnh.
* Các PDF chỉ có hình ảnh sẽ được phát hiện lại và cảnh báo cho bạn về sự tồn tại của chúng.
* Giờ đây có thể điều hướng qua các hình ảnh và hình vẽ bằng `g`/`Shift+G` và `f`/`Shift+F`, tương ứng.
* Paperback sẽ giờ đây tôn trọng cài đặt chế độ tối của ứng dụng của bạn.
* Đã xóa hỗ trợ DAISY XML, vì nó không còn cần thiết.
* Chuyển lại sử dụng điều hướng chữ cái đầu tiên Win32 gốc trong cây mục lục.
* Hộp thoại lỗi tải bây giờ hiển thị các thông báo lỗi chi tiết hơn.
* Chế độ xem web bây giờ sẽ mở nhanh hơn và mượt mà hơn.

## Version 0.8.2
* Đã thêm hỗ trợ trang cho tài liệu RTF!
* Sửa lỗi khi mở chế độ xem web trong các tệp epub chứa liên kết bên ngoài sẽ tự động kích hoạt chúng.
* Sửa lỗi khi trình phân tích cú pháp RTF không đặt khoảng cách giữa các từ trong một số trường hợp hiếm.
* Sửa các đoạn văn bị chia thành nhiều dòng ngắn trong một số tài liệu PDF.
* Tài liệu PDF hiện có hỗ trợ điều hướng liên kết và tiêu đề cơ bản!
* Các tab RTF và dấu ngắt dòng hiện được hiển thị chính xác như chúng xuất hiện trong tài liệu.
* Chuyển trở lại thư viện pdfium đã được chứng minh để phân tích cú pháp PDF, làm cho việc hiển thị PDF đáng tin cậy hơn nhiều lần nữa.

## Phiên bản 0.8.1
* Đã thêm Ctrl+Shift+T để mở lại tài liệu được đóng lần cuối.
* Hộp thoại Tất cả tài liệu hiện hỗ trợ chọn nhiều tài liệu để mở cùng một lúc.
* Sửa một số lỗi với trình phân tích cú pháp RTF.
* Sửa đường dẫn tệp chứa các ký tự không phải ASCII (chẳng hạn như Bosnian š, č, ć, ž) bị hỏng khi mở tệp thông qua phiên bản Paperback thứ hai.
* Sửa văn bản PDF được đọc theo thứ tự sai và khoảng cách không chính xác xung quanh các từ được viết hoa.
* Sửa việc tải tài liệu chậm khi mở các tệp lớn.
* Sửa việc bản địa hóa các nút Có/Không trong các hộp thoại xác nhận.

## Version 0.8.0
* Đã thêm các bản dịch sang Tiếng Nhật, Tiếng Trung Giản thể và Tiếng Việt!
* Đã thêm một trình cập nhật tự động sẽ thay thế phiên bản Paperback hiện tại của bạn thay vì chỉ tải xuống phiên bản mới!
* Đã thêm phản hồi âm thanh tùy chọn khi đạt được dấu trang hoặc ghi chú, cảm ơn Andre Louis vì những âm thanh!
* Đã thêm hỗ trợ tài liệu RTF!
* Đã thêm hỗ trợ cho tài liệu DAISY XML.
* Đã thêm hỗ trợ cho tệp Flat Open Document Text!
* Đã thêm hỗ trợ cho các bản trình bày Flat Open Document!
* Đã thêm hỗ trợ cho các dấu phân cách với s và shift+s.
* Bất kỳ chuyển động nào lớn hơn 300 ký tự sẽ tự động được thêm vào lịch sử điều hướng của bạn.
* Đã sửa việc khôi phục cửa sổ Paperback từ khay hệ thống.
* Đã sửa tài liệu Markdown hiển thị văn bản thô thay vì HTML được kết xuất trong Chế độ xem web.
* Đã sửa bảng không hiển thị đúng cách trong tệp Markdown.
* Các PDF chỉ có hình ảnh sẽ cảnh báo bạn về sự tồn tại của chúng khi bạn cố gắng tải một tệp.
* Nhúng thông tin phiên bản đúng cách trong tệp thực thi Paperback.
* Chia hộp thoại tùy chọn thành các tab để dễ sử dụng và điều hướng.
* Chuyển sang Hayro để phân tích cú pháp PDF, dẫn đến độ tin cậy cao hơn, tốc độ nhanh hơn và ít DLL hơn.
* Viết lại toàn bộ ứng dụng bằng Rust. Codebase mới an toàn hơn, tải tài liệu nhanh hơn và dễ bảo trì và mở rộng hơn.
* Menu ngữ cảnh của điều khiển văn bản sẽ bao gồm các hành động dành riêng cho trình đọc thay vì các mục chung chung như cắt và dán.

## Phiên bản 0.7.0
* Đã thêm hỗ trợ bảng cho các tài liệu dựa trên HTML và XHTML! Điều hướng giữa các bảng bằng T và Shift+T, và nhấn Enter để xem một bảng trong chế độ xem web.
* Đã thêm tính năng hiển thị web cơ bản! Nhấn Ctrl+Shift+V để mở phần hiện tại của tài liệu của bạn trong trình hiển thị dựa trên web, hữu ích cho nội dung như định dạng phức tạp hoặc mẫu mã.
* Đã thêm bản dịch tiếng Nga, cảm ơn Ruslan Gulmagomedov!
* Đã thêm nút Xóa tất cả vào hộp thoại Tất cả tài liệu.
* Trình kiểm tra cập nhật hiện hiển thị ghi chú phát hành khi có phiên bản mới có sẵn.
* Đã sửa việc khôi phục cửa sổ từ khay hệ thống.
* Đã sửa bản dịch nút Có/Không trong các hộp thoại xác nhận.
* Đã sửa tải cấu hình khi chạy với quyền quản trị viên.
* Đã sửa xử lý nhận xét trong tài liệu XML và HTML.
* Đã sửa phân tích cú pháp TOC trong sách Epub 2.
* Đã sửa điều hướng đến mục tiếp theo có cùng chữ cái trong mục lục.
* Đã sửa hộp thoại tìm kiếm không ẩn đúng cách khi sử dụng nút tiếp theo/trước đó.
* Đã sửa TOC epub đôi khi đưa bạn đến mục sai.
* Đã sửa các vấn đề xử lý khoảng trắng khác nhau trong các thẻ XML, HTML và pre.
* Đã sửa lỗi sai lệch một trong điều hướng liên kết.
* Đã sửa một số sách có khoảng trắng ở cuối dòng của chúng.
* Đã sửa các vấn đề trình phân tích cú pháp khác nhau.
* Các mục menu liên quan đến Dấu trang cũng như danh sách các phần tử bây giờ được tắt đúng cách khi không có tài liệu nào được mở.
* Cải thiện xử lý danh sách trong nhiều định dạng tài liệu khác nhau.
* Cải thiện quy trình dịch cho những người đóng góp.
* Nhiều tái cấu trúc nội bộ, chuyển phần lớn logic kinh doanh của ứng dụng từ C++ sang Rust để cải thiện hiệu suất và khả năng bảo trì.

## Phiên bản 0.6.1
* Đã thêm hỗ trợ PDF bảo vệ bằng mật khẩu!
* Đã thêm một tính năng rất cơ bản để đi đến vị trí trước/tiếp theo. Nếu bạn nhấn enter trên một liên kết nội bộ và nó di chuyển con trỏ của bạn, vị trí đó sẽ được ghi nhớ và có thể điều hướng bằng alt+left/right arrows.
* Đã thêm danh sách các phần tử! Hiện tại nó chỉ hiển thị một cây của tất cả các tiêu đề trong tài liệu của bạn hoặc một danh sách các liên kết, nhưng có các kế hoạch để mở rộng nó trong tương lai.
* Đã thêm tùy chọn để khởi động Paperback ở chế độ phóng to theo mặc định.
* Đã sửa các liên kết trong một số tài liệu Epub không hoạt động đúng.
* Đã sửa phân tích cú pháp Epub TOCs chứa các đường dẫn tương đối.
* Đã sửa một số tài liệu epub không hiển thị tiêu đề hoặc tác giả.
* Đã sửa các tiêu đề của một số chương epub không hiển thị đúng cách trong hộp thoại TOC.
* Đã sửa việc bạn không thể sử dụng phím cách để kích hoạt các nút OK/cancel trong hộp thoại TOC.
* Cải thiện cách xử lý các tiêu đề trong tài liệu Word.
* Bạn sẽ nhận được phản hồi bằng lời nói nếu danh sách tài liệu gần đây trống khi bạn cố gắng mở hộp thoại.

## Version 0.6.0
* Một tùy chọn mới để hiển thị menu go dưới dạng nhỏ gọn hơn nhiều đã được thêm vào hộp thoại tùy chọn, được chọn theo mặc định.
* Đã thêm một tùy chọn để điều hướng theo các phần tử cấu trúc có thể quấn lại.
* Đã thêm một tùy chọn vào menu Công cụ để mở thư mục chứa tài liệu hiện đang được lưu ý.
* Đã thêm một hệ thống cập nhật khá đơn giản nhưng rất hiệu quả.
* Đã thêm tính năng bộ hẹn giờ ngủ cơ bản, có thể truy cập bằng Ctrl+Shift+S.
* Đã thêm hỗ trợ phân tích ebook FB2!
* Đã thêm hỗ trợ phân tích bản trình bày OpenDocument!
* Đã thêm hỗ trợ phân tích tệp OpenDocument Text!
* Dấu trang giờ đây có thể được tạo để đánh dấu toàn bộ dòng hoặc chỉ đánh dấu một số văn bản được chỉ định. Nếu bạn không có lựa chọn nào hoạt động khi đặt dấu trang, hành vi sẽ giống như trước 0.6, và nó sẽ đánh dấu toàn bộ dòng. Tuy nhiên, nếu bạn chọn một số văn bản, chỉ văn bản đó sẽ được đưa vào dấu trang.
* Dấu trang giờ đây có thể có ghi chú văn bản tùy chọn được đính kèm! Điều hướng giữa các dấu trang có chứa ghi chú với N và Shift+N, hoặc bật hộp thoại dấu trang với tất cả dấu trang, chỉ ghi chú hoặc chỉ dấu trang không có ghi chú được chọn bằng các phím tắt cụ thể.
* Dấu trang trong hộp thoại dấu trang sẽ không còn có tiền tố "dấu trang x" phiền toái.
* Các sách Epub chứa nội dung HTML giả vờ là XML sẽ được xử lý đúng cách.
* Đã sửa lỗi tải các tài liệu Markdown lớn.
* Đã sửa lỗi nhấn space trong chế độ xem cây mục lục kích hoạt nút OK.
* Đã sửa lỗi xử lý khoảng trắng ở đầu các thẻ pre trong cả tài liệu HTML và XHTML.
* Đã sửa lỗi kiểm soát văn bản không phục hồi lại trọng tâm đôi khi khi trở lại cửa sổ Paperback.
* Đã sửa lỗi trường văn bản trong hộp thoại đi đến phần trăm không cập nhật giá trị của thanh trượt.
* Đã sửa lỗi kết xuất ID HTML tùy chỉnh trong tài liệu Markdown.
* HTML bên trong các khối mã Markdown sẽ được kết xuất đúng cách.
* Nếu tải một sách bằng tham số dòng lệnh trong khi có phiên bản Paperback hiện có đang chạy, bạn sẽ không còn gặp lỗi nếu việc tải tài liệu của bạn mất hơn 5 giây.
* Nếu chạy Paperback với quyền quản trị viên, cấu hình sẽ được tải và lưu đúng cách.
* Giờ đây có thể xóa một dấu trang trực tiếp từ trong hộp thoại dấu trang.
* Giờ đây có thể nhập và xuất dấu trang và vị trí đọc của bạn cho một tài liệu cụ thể. Tệp được tạo ra được đặt tên theo tệp có phần mở rộng .paperback. Nếu tìm thấy một tệp như vậy trong cùng thư mục với tệp trong quá trình tải, nó sẽ được tải tự động. Nếu không, bạn có thể nhập chúng thủ công bằng một mục trong menu Công cụ.
* Liên kết bên trong tài liệu giờ đây được hỗ trợ đầy đủ! Sử dụng k và shift+k để di chuyển tiến và lùi qua các liên kết, và nhấn enter để mở/kích hoạt một liên kết.
* Nhiều cấu trúc lại nội bộ, làm cho ứng dụng nhanh hơn và tệp nhị phân nhỏ hơn.
* Nội dung Markdown giờ đây được xử lý trước để tuân thủ CommonMark trước khi kết xuất.
* Điều hướng theo danh sách và các mục của chúng giờ đây được hỗ trợ đầy đủ! Sử dụng L và Shift+L để xem danh sách, và I và Shift+I để xem qua các mục danh sách.
* Phím xóa Numpad giờ đây hoạt động để xóa tài liệu khỏi thanh tab ngoài phím xóa bình thường.
* Paperback giờ đây có thể tùy chọn thu nhỏ vào khay hệ thống của bạn! Tùy chọn này tắt theo mặc định, nhưng bật nó sẽ làm cho tùy chọn thu nhỏ trong menu hệ thống đặt Paperback vào khay của bạn, có thể khôi phục bằng cách nhấp vào biểu tượng được tạo ra.
* Paperback giờ đây hoàn toàn có thể dịch được! Danh sách các ngôn ngữ được hỗ trợ hiện tại khá nhỏ, nhưng nó không ngừng phát triển!
* Paperback giờ đây có một trang web chính thức, tại [paperback.dev](https://paperback.dev)!
* Tài liệu PPTX giờ đây sẽ hiển thị một mục lục cơ bản, chứa tất cả các slide.
* Đường dẫn đầy đủ đến tài liệu được mở sẽ được hiển thị trong hộp thoại Thông tin tài liệu.
* Trình cài đặt giờ đây bao gồm một tùy chọn để xem tệp readme trong trình duyệt sau khi cài đặt.
* Danh sách Tài liệu gần đây đã được mở rộng đáng kể! Thay vì chỉ hiển thị cho bạn 10 tài liệu cuối cùng bạn mở, nó sẽ hiển thị cho bạn một số có thể tùy chỉnh, với phần còn lại của các tài liệu bạn đã mở có thể truy cập được thông qua một hộp thoại nhỏ.
* Nhiều cải tiến nhỏ cho các trình phân tích cú pháp trên khắp bảng, bao gồm đặt một dòng trống giữa các slide trong bản trình bày PPTX, sửa chữ xử lý dòng mới bên trong các đoạn trong tài liệu word, và thêm dấu đầu dòng vào các mục danh sách.

## Phiên bản 0.5.0
* Đã thêm hỗ trợ tài liệu Microsoft Word!
* Đã thêm hỗ trợ cho các bài thuyết trình PowerPoint!
* Đã sửa các mục menu nhất định không bị vô hiệu hóa khi không có tài liệu nào mở.
* Đã sửa hướng của thanh trượt Đi đến Phần Trăm.
* Đã sửa mục lục trong sách Epub với đường dẫn tệp được mã hóa URL và/hoặc ID đoạn.
* Đã sửa khoảng trắng bị loại bỏ khỏi các tiêu đề XHTML theo những cách kỳ lạ.
* Đã sửa xử lý khoảng trắng bên trong các thẻ pre lồng nhau trong tài liệu HTML.
* Tài liệu HTML và Markdown hiện đã hỗ trợ tính năng mục lục! Khi bạn tải một tài liệu HTML/Markdown, Paperback sẽ xây dựng mục lục của riêng nó dựa trên cấu trúc của các tiêu đề trong tài liệu của bạn, và nó sẽ hiển thị điều đó cho bạn trong hộp thoại `Ctrl+T`.
* Tài liệu HTML sẽ có tiêu đề được đặt trong thẻ title, nếu nó tồn tại. Nếu không, chúng sẽ tiếp tục sử dụng tên tệp mà không có phần mở rộng.
* Chuyển đổi từ UniversalSpeech sang sử dụng vùng trực tiếp để báo cáo lời nói. Điều này có nghĩa là không có DLL trình đọc màn hình nào được vận chuyển cùng với chương trình nữa, và sẽ hỗ trợ nhiều trình đọc màn hình hơn, chẳng hạn như Microsoft Narrator.
* Chuyển đổi thư viện zip để cho phép mở một loạt sách epub rộng hơn.
* Hộp thoại hỏi bạn có muốn mở tài liệu của bạn dưới dạng văn bản thuần túy đã được hoàn toàn làm lại, và bây giờ nó cho phép bạn mở tài liệu của bạn dưới dạng văn bản thuần túy, HTML hoặc Markdown.
* Hộp thoại Đi đến Phần Trăm hiện bao gồm một trường văn bản cho phép bạn nhập theo cách thủ công một phần trăm để nhảy đến.
* Trình phân tích HTML hiện sẽ công nhận dd, dt và dl là các phần tử danh sách.
* Mục lục trong sách Epub sẽ được bảo toàn chính xác một lần nữa.
* Khoảng trắng không phân chia Unicode hiện được xem xét khi loại bỏ các dòng trống.
* Bạn sẽ không còn được hỏi cách bạn muốn mở một tệp không được nhận dạng mỗi lần bạn tải nó nữa, chỉ lần đầu tiên.

## Version 0.4.1
* Đã thêm một biểu tượng menu bắt đầu tùy chọn vào trình cài đặt.
* Mục lục bây giờ sẽ sạch hơn trong một số trường hợp, ví dụ nếu bạn có một mục con và mục cha có cùng văn bản ở cùng vị trí, bây giờ bạn sẽ chỉ nhìn thấy mục cha.
* Đã sửa mục lục trong các tài liệu CHM nhất định.
* Đã sửa mục lục trong các sách Epub 3 có đường dẫn tuyệt đối trong chúng.
* Các tài liệu CHM bây giờ sẽ hiển thị tiêu đề của chúng được đặt trong tệp siêu dữ liệu.

## Phiên bản 0.4.0
* Đã thêm hỗ trợ tệp CHM!
* Đã thêm hỗ trợ dấu trang! Bạn có thể có bao nhiêu dấu trang tùy thích trong nhiều tài liệu. Bạn có thể nhảy về phía trước và phía sau thông qua chúng bằng b và shift+b, đặt một cái bằng control+shift+b, và mở một hộp thoại để nhảy đến một dấu trang cụ thể bằng control+b.
* Đã thêm trình cài đặt bên cạnh tệp zip mang theo! Trình cài đặt sẽ cài đặt Paperback vào thư mục Program Files của bạn, và tự động thiết lập liên kết tệp cho bạn.
* Các tệp văn bản với BOM hiện sẽ được giải mã đúng cách, và BOM sẽ không còn được hiển thị ở đầu văn bản nữa.
* Đã thêm nhiều thông tin hơn vào thanh trạng thái. Nó sẽ hiển thị cho bạn dòng hiện tại, ký tự và phần trăm đọc của bạn.
* Nhận xét HTML, cũng như nội dung của các thẻ script và style, sẽ không còn được hiển thị trong đầu ra văn bản.
* Nếu chuyển một đường dẫn tương đối đến Paperback trên dòng lệnh, nó sẽ giải quyết nó một cách chính xác.
* Chuyển động Phần Trăm hiện được xử lý bởi hộp thoại dựa trên thanh trượt riêng của nó, có thể truy cập bằng control+shift+g.
* Các tài liệu không có tiêu đề hoặc tác giả được biết đến sẽ luôn có một mặc định.
* Logic lưu vị trí hiện thông minh hơn nhiều và chỉ nên ghi vào đĩa khi thực sự cần thiết.
* Tài liệu bạn tập trung khi đóng Paperback hiện được ghi nhớ trong các lần khởi động lại ứng dụng.
* Đầu vào vào các hộp thoại Đi đến Dòng và Đi đến Trang hiện sẽ được xử lý chặt chẽ hơn.
* Đã sửa lỗi điều hướng mục lục trong sách epub 3 có các đường dẫn tương đối trong các bộ lưu trữ của chúng.

## Phiên bản 0.3.0
* Đã sửa mục lục trong sách epub có manifest được mã hóa URL.
* Đã sửa điều hướng tiêu đề trong tài liệu HTML chứa các ký tự Unicode đa byte.
* Đã sửa mức sử dụng CPU cao trong các tài liệu có tiêu đề dài do một lỗi quay trở lại trong wxWidgets.
* Đã sửa việc tải các tệp văn bản UTF-8.
* Đã sửa các mục TOC lồng nhau trong sách Epub đặt con trỏ của bạn ở vị trí sai.
* Đã sửa sự cố khi thoát ứng dụng trong một số trường hợp nhất định.
* Đã thêm hộp kiểm trong hộp thoại Các tùy chọn để bật hoặc tắt Tự động ngắt dòng!
* Giờ đây có thể quyên góp cho sự phát triển của Paperback, thông qua mục quyên góp mới trong menu Trợ giúp hoặc thông qua liên kết tài trợ dự án này ở cuối trang chính kho GitHub.
* Các tài liệu Markdown giờ đây sẽ luôn có tiêu đề, và Paperback giờ đây sẽ có thể tải hầu như bất kỳ tệp Markdown nào.
* Các tài liệu PDF giờ đây sẽ luôn có tiêu đề, ngay cả khi siêu dữ liệu bị thiếu.
* Chuyển đổi thư viện PDF sang thư viện được sử dụng trong Chromium, dẫn đến phân tích PDF đáng tin cậy hơn nhiều trên toàn bộ.
* Giờ đây bạn chỉ có thể chạy một phiên bản Paperback cùng một lúc. Chạy paperback.exe với tên tệp khi nó đã chạy sẽ mở tài liệu đó trong phiên bản đang chạy.
* Bây giờ bạn có thể nhấn phím xóa trên một tài liệu trong điều khiển tab để đóng nó.

## Version 0.2.1
* Đã thêm tổng số trang vào nhãn trang trong hộp thoại Đi đến Trang.
* Cho phép sử dụng Tab từ nội dung tài liệu để truy cập danh sách các tài liệu đã mở.
* Đã sửa các phím tắt tiêu đề đôi khi mở các tài liệu gần đây nếu bạn có đủ số lượng.
* Paperback sẽ loại bỏ các dấu gạch nối mềm không cần thiết từ đầu ra văn bản.
* Đã sửa việc điều hướng tiêu đề đôi khi đặt bạn ở ký tự sai.

## Phiên bản 0.2.0
* Đã thêm hỗ trợ tài liệu markdown!
* Đã thêm hỗ trợ tài liệu PDF, bao gồm khả năng điều hướng giữa các trang!
* Đã thêm các phím tắt để điều hướng theo tiêu đề trong nội dung HTML, bao gồm sách epub và tài liệu markdown. Các phím tắt này được thiết kế để hoạt động tương tự như trình đọc màn hình.
* Đã sửa tải các epubs có tên tệp được mã hóa URL trong bản kê khai của chúng.
* Đã sửa tải các sách epub 3 có XHTML được nhúng bên trong chúng.
* Một thông báo sẽ được đọc lên nếu tài liệu không hỗ trợ mục lục hoặc các phần, thay vì các mục menu bị vô hiệu hóa.
* Đã thêm menu tài liệu gần đây! Hiện tại nó lưu trữ 10 tài liệu được mở cuối cùng của bạn, và nhấn Enter trên một trong số chúng sẽ mở nó để đọc.
* Đã viết lại hoàn toàn hộp thoại Tìm kiếm, giúp sử dụng dễ dàng hơn nhiều, đồng thời thêm lịch sử 25 tìm kiếm cuối cùng và hỗ trợ biểu thức chính quy!
* Các tài liệu đã mở trước đây hiện được ghi nhớ khi khởi động lại ứng dụng. Điều này có thể cấu hình thông qua mục tùy chọn mới trong menu Công cụ.
* Đã thêm shift+f1 để mở readme trực tiếp trong chính Paperback.

## Phiên bản 0.1.0
* Phiên bản đầu tiên.
