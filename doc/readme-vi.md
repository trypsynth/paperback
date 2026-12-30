<!-- machine-translated from doc/readme.md (source-hash: ac4ca499d080f25a; sections: dac496c9,18e87931,7468e0be,c866148d,1387e8b7,cc45f088,b8d2b5fb,61da175c,cc050e36,c991651a,c0301694,d3762a01,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback - version 1.3

## Giới thiệu

Paperback là trình đọc dành cho ebooks, tài liệu và sách nói. Sách EPUB, tệp PDF, tệp Word và nhiều định dạng khác mở cạnh nhau trong các tab, và bạn có thể di chuyển, tìm kiếm và đặt dấu trang cho tất cả bằng cùng một bộ lệnh. Paperback cũng có thể đọc to bất kỳ tài liệu nào trong số đó.

Paperback hoạt động đầy đủ với trình đọc màn hình, nhưng không chỉ dành cho người khiếm thị: bạn có thể chọn phông chữ, cỡ chữ, màu sắc và khoảng cách phù hợp với mình.

## Yêu cầu hệ thống

Paperback chạy trên Windows 10 trở lên, macOS 15 trở lên và hầu hết các hệ thống Linux. Trên iPhone và iPad, ứng dụng cần iOS 17 trở lên, còn trên Android thì cần Android 7 trở lên. Các ứng dụng di động có sẵn trên App Store và Google Play.

## Các tính năng

* Không cần cài đặt thêm gì để bắt đầu đọc.
* Sách lớn mở trong chốc lát, ngay cả trên máy tính cũ.
* Giữ bao nhiêu tài liệu mở trong các tab tùy ý bạn.
* Lưu vị trí đọc chính xác của bạn trên mọi tài liệu bạn mở.
* Tùy chọn nhớ những tài liệu bạn có mở khi đóng chương trình, và khôi phục chúng khi khởi động tiếp theo.
* Bao gồm chức năng điều hướng tương tự như chế độ duyệt web của nhiều trình đọc màn hình để nhanh chóng và dễ dàng điều hướng qua các tài liệu.
* Bao gồm hộp thoại tìm kiếm mạnh mẽ, với các tính năng như lịch sử và hỗ trợ biểu thức chính quy.
* Có thể chạy hoàn toàn di động, hoặc cài đặt với liên kết tệp được thiết lập tự động.
* Mở hơn hai mươi định dạng, được liệt kê trong phần Các loại tệp được hỗ trợ hiện nay.
* Trình bày sách để đọc thoải mái bằng mắt: hình ảnh nằm đúng vị trí, có khoảng cách quanh các tiêu đề, trang tùy chọn có màu giấy, và trong Cài đặt > Giao diện, các dòng được giới hạn ở khoảng số ký tự bạn chọn, nên trình đọc màn hình cũng đọc từng dòng như vậy.
* Đọc to bất kỳ tài liệu nào bằng giọng nói bạn chọn, nhanh hay chậm tùy ý bạn.
* Phát audiobooks, với tốc độ có thể điều chỉnh và dấu trang nhớ thời gian chính xác.
* Đọc các trang PDF được quét bằng OCR tích hợp trong Windows và macOS, hoặc với Tesseract trên Linux.
* Quét các tài liệu giấy từ máy quét giấy phẳng hoặc tự động, đọc từng bước to tiếng, và đọc chúng bằng OCR.
* Dấu trang và ghi chú, để bạn có thể đánh dấu vị trí của mình và quay lại.
* Mọi phím tắt bàn phím đều có thể được thay đổi.
* Mở tài liệu trực tiếp từ liên kết http và https, và tải xuống lại khi bạn mở lại chúng hoặc nhấn `F5`, giữ vị trí đọc và dấu trang của bạn. Khi khôi phục các tài liệu bạn đã mở, nó sẽ tải xuống lại các tài liệu từ liên kết có kích thước 2 MB hoặc nhỏ hơn.
* Đi kèm với `pb`, một công cụ dòng lệnh chuyển đổi bất kỳ tài liệu được hỗ trợ nào thành HTML, Markdown, hoặc văn bản thuần túy. Nó chấp nhận bao nhiêu tài liệu tuỳ ý bạn cung cấp, mở rộng `*.pdf` và tương tự nên cùng một dòng lệnh hoạt động trên Windows, và có thể ghi một tệp cho mỗi tài liệu vào một thư mục, chuyển đổi nhiều tài liệu cùng một lúc (tùy chọn `--jobs` đặt bao nhiêu). Nó cũng có thể đọc danh sách các tài liệu từ một tệp hoặc từ stdin bằng `--files-from`, và chuyển đổi tài liệu trực tiếp từ liên kết http và https.
* Chuyển đổi tài liệu bằng Scribe cho Documents, dịch vụ hỗ trợ tiếp cận của Pneuma Solutions, trên Windows và macOS, và đọc kết quả khi nó đến.

## Khả năng tương thích với Trình đọc màn hình

Bìa mềm hoạt động tốt với tất cả các trình đọc màn hình chính. Tuy nhiên, có hai vấn đề đã biết đối với người dùng JAWS.

### JAWS và Hiển thị Chữ Nổi

Nếu bạn sử dụng JAWS với một hiển thị chữ nổi, bạn có thể thấy rằng các đoạn dài bị cắt ngắn khi di chuyển về phía trước bằng các phím điều hướng của hiển thị. Lệnh đọc các đoạn hiện tại cũng bị ảnh hưởng. Đây là một lỗi trong cách xử lý điều khiển văn bản RICHEDIT50W của JAWS, không phải điều gì trong Bìa mềm, và đây là một lỗi mất khá lâu để tìm ra giải pháp vì sự nhiệt tình của Vispero trong việc phản hồi các vấn đề với phần mềm mã nguồn mở.

Cách giải quyết, cuối cùng được phát hiện thông qua nhóm thảo luận JAWS sau nhiều tháng chờ đợi, là chỉnh sửa `paperback.jcf` và đặt "Braille Presentation and Panning" thành "Always use DOM if available". Bạn cũng sẽ muốn bật "Pan Text by Paragraph", nếu không hiển thị của bạn sẽ ở lại các đoạn hoạt động thay vì tiến tới. Với cả hai cài đặt được đặt tại chỗ, di chuyển sẽ hoạt động chính xác.

### JAWS và các tin nhắn của Bìa mềm

Bìa mềm phát ra các thông báo như "Không có trang nào." hoặc "Tài liệu này không có âm thanh." dưới dạng thông báo khả năng truy cập, đây là điều cho phép trình đọc màn hình phát âm thanh chúng qua bất kỳ điều gì nó đang phát. JAWS chỉ thực hiện những điều đó khi "Enable accessible notification events" được bật cho ứng dụng, và trên một số máy thì không.

Nếu JAWS không nói gì khi bạn nhấn một phím sẽ báo cáo điều gì đó, hãy mở Cài đặt Trung tâm với Bìa mềm ở phía trước (`Insert+6`), tìm kiếm "notification", rồi đánh dấu "Enable accessible notification events". Điều đó ghi cài đặt vào `paperback.jcf`, vì vậy nó chỉ áp dụng cho Bìa mềm.

## Các loại tệp được hỗ trợ hiện tại

Paperback hỗ trợ các định dạng và phần mở rộng sau:

* Tệp âm thanh (`.flac`, `.ogg`, `.oga`, `.opus`, `.wav`, `.aif`, `.aiff`), được chia thành các chương khi tệp FLAC, Ogg hoặc Opus có chương
* Sách nổi BARD từ Thư viện Quốc gia Dịch vụ, được đọc dưới dạng một cuốn sách của tất cả các tập của chúng, được dịch ngược lại bằng mã nổi được đặt tên trong gói của chúng (tệp `.zip` mà BARD tải xuống, hoặc tệp `.bopf` của nó sau khi giải nén)
* Tệp Braille Ready Files và sách Portable Embosser Format, được dịch ngược lại thành bản in bằng bảng Braille bạn chọn (`.brf`, và `.brl` từ Duxbury và MicroBraille, `.pef`). Một cuốn sách tiếng Anh được đọc theo mã mà nó đang dùng, EBAE hoặc UEB, ngay cả khi bảng của bạn là mã còn lại, vì tệp không cho biết đó là mã nào. Xem > Mã Braille đặt mã cho một cuốn sách theo cách thủ công.
* Tệp Braille tiếng Nhật từ BES và các trình soạn thảo ghi ra định dạng này, được dịch ngược thành kana bằng trình dịch Braille tiếng Nhật của [MOMO](https://github.com/ji6czd/momo) (`.bes`, `.bet`). Kanji không thể khôi phục lại, vì khi chuyển một văn bản sang Braille thì chỉ giữ lại cách đọc của nó. Những dòng mà người chuyển soạn đánh dấu là tiêu đề cũng là tiêu đề trong Paperback, và tạo nên mục lục.
* Lưu trữ sách truyện tranh (`.cbz`, `.cbr`)
* Tệp trợ giúp CHM (`.chm`)
* Sách DAISY (`.opf`, `.zip`)
* Sách eBraille, được đọc bằng bản in khi chúng bao gồm, và nếu không thì được dịch ngược lại bằng mã nổi mà chúng đặt tên (`.ebrl`, hoặc tệp `.opf` của một sách chưa được nén)
* Sách EPUB (`.epub`, hoặc tệp `.opf` của một sách chưa được nén)
* Sách điện tử FB2 (`.fb2`)
* Hướng dẫn GNU Info (`.info`, được nén gzip hoặc không, và hướng dẫn chia nhỏ được mở từ bất kỳ phần nào của chúng)
* Tài liệu HTML (`.htm`, `.html`, `.shtml`, `.xhtml`)
* Sách Kurzweil 1000, với dấu trang của chúng làm mục lục, cùng các liên kết và ghi chú văn bản của chúng (`.kes`)
* Trang hướng dẫn, cả `man` và BSD `mdoc` (`.1` đến `.9`, `.man`, `.roff`, và các dạng được nén gzip của mỗi)
* Tài liệu Markdown (`.md`, `.markdown`, `.mdx`, `.mdown`, `.mdwn`, `.mkd`, `.mkdn`, `.mkdown`, `.ronn`)
* Tài liệu Microsoft Word (`.docx`, `.docm`, `.doc`)
* Sách âm thanh M4B (`.m4b`)
* Sách MOBI/Kindle (`.mobi`, `.azw`, `.azw3`)
* Sách âm thanh MP3 (`.mp3`)
* Bài thuyết trình OpenDocument (`.odp`, `.fodp`)
* Tệp văn bản OpenDocument (`.odt`, `.fodt`)
* Tệp trợ giúp và sách OS/2, với hình ảnh của chúng (`.inf`, `.hlp`)
* Tài liệu PDF (`.pdf`)
* Tệp trợ giúp Qt, tài liệu mà Qt Assistant và Qt Creator đọc, chẳng hạn như của chính Qt và CMake (`.qch`)
* Sách QRead, các bản sao QRead đã lưu của mỗi cuốn sách nó mở (`.qrd`)
* Bài thuyết trình PowerPoint (`.pptx`, `.pptm`, `.ppt`)
* Lưu trữ RAR của sách, mở giống như zip, với danh sách để chọn khi một danh sách chứa nhiều danh sách (`.rar`)
* Tài liệu reStructuredText (`.rst`, `.rest`)
* Tài liệu RTF (`.rtf`)
* Tài liệu Windows Write (`.wri`)
* Tệp WinHelp (`.hlp`)
* Tài liệu XPS và OpenXPS (`.xps`, `.oxps`)
* Tệp văn bản thường và tệp nhật ký (`.txt`, `.log`)

## Quét tài liệu

Tệp > Quét tài liệu quét giấy bằng máy quét của bạn và mở nó dưới dạng tài liệu mà bạn có thể đọc, tìm kiếm và xuất. Paperback sử dụng hỗ trợ quét riêng của hệ thống: Windows Image Acquisition trên Windows, Image Capture trên macOS, và SANE trên Linux. Máy quét mạng hoạt động với ứng dụng quét riêng của hệ thống của bạn cũng hoạt động ở đây, không cần trình điều khiển bổ sung. Không có cửa sổ máy quét nào xuất hiện: Paperback thông báo bằng giọng nói từng bước thay thế.

### Chọn máy quét

Lần đầu tiên, Paperback tìm kiếm các máy quét, quá trình này có thể mất vài giây, và liệt kê chúng. Sau đó nó sử dụng máy quét bạn đã sử dụng lần cuối, vì vậy quét là một mục menu và một lần nhấn Enter. Để sử dụng máy quét khác, hãy chọn Tìm máy quét khác trong hộp thoại Quét tài liệu.

Trong hộp thoại Quét tài liệu bạn chọn:

* Nguồn: Mặt phẳng (kính), Cấp giấy tài liệu, một bên, hoặc Cấp giấy tài liệu, cả hai bên. Chỉ các nguồn mà máy quét của bạn có được liệt kê.
* Màu: Thang xám, là mặc định, hoặc Màu. OCR đọc thang xám cũng như màu, và các trang thang xám nhỏ hơn một phần ba kích thước.
* Độ phân giải: 300 DPI theo mặc định, đó là thứ mà OCR hoạt động tốt nhất. Không phải mọi máy quét đều cung cấp mọi độ phân giải; nếu máy của bạn không có, Paperback sẽ thông báo điều đó.
* Bỏ qua trang trống, dành cho cấp giấy tài liệu. Nó tắt trừ khi bạn bật nó lên. Xem bên dưới.

Paperback ghi nhớ những cài đặt này cho mỗi máy quét riêng biệt.

### Quét từ mặt phẳng

Đặt một trang úp xuống trên kính và chọn Quét. Paperback quét nó, đọc nó bằng OCR, mở tài liệu và cho bạn biết số trang và số từ nó tìm thấy, ví dụ "Trang 1: 245 từ." Đối với các ngôn ngữ được viết mà không có khoảng cách giữa các từ, chẳng hạn như tiếng Trung, tiếng Nhật hoặc tiếng Thái, nó đếm ký tự thay thế. Sau đó đặt trang tiếp theo lên kính và nhấn Enter để quét nó, hoặc nhấn Escape để kết thúc. Khi bạn kết thúc, bạn sẽ được đưa đến tài liệu, ở trang đầu tiên.

### Quét từ khay nạp tài liệu

Nạp các trang và chọn Quét. Paperback quét tất cả các trang, thông báo trang đầu tiên khi văn bản của nó được đọc, rồi cứ vài giây lại cho biết đến lúc đó đã có bao nhiêu trang, để lời nói không bị tụt lại so với khay nạp. Mọi trang đều được giữ lại; trang không có gì trên đó sẽ được ghi chú là có vẻ trống, vì có thể nó bị đặt sai mặt. Khi khay nạp hết giấy, Paperback cho bạn biết đã quét bao nhiêu trang, theo sau là bất kỳ điều gì nó nhận thấy về từng trang cụ thể (bị xoay, trống, không thẳng hàng). Để quét thêm trang vào cùng một tài liệu, hãy nạp chúng và nhấn Enter; nhấn Escape để kết thúc. Nếu bạn nhấn Escape trong khi khay nạp vẫn đang quét, Paperback sẽ hỏi trước khi dừng lại.

Khay nạp tài liệu, cả hai mặt, quét mặt trước và mặt sau của mỗi trang tính và giữ cả hai.

Nếu bạn chọn Bỏ qua trang trống, Paperback sẽ loại bỏ các trang trống hoặc mặt trống, vì vậy một chồng chỉ in một mặt sẽ chỉ còn các trang đã in, và với cả hai mặt thì cũng vậy, bất kể bạn nạp theo chiều nào. Một trang được tính là trống nếu không có mực trên đó, hoặc nếu mực duy nhất của nó là mực thấm qua từ mặt bên kia của giấy mỏng. Một trang có mực mà OCR không thể đọc được, chẳng hạn như ảnh, chữ viết tay, bảng số liệu hoặc ngôn ngữ mà OCR chưa được thiết lập, sẽ được giữ lại và được ghi chú là không tìm thấy văn bản. Tùy chọn này tắt theo mặc định, vì một trang chỉ có chữ ký mờ nhạt vẫn có thể trông như trống. Khi bật, ở cuối Paperback sẽ tóm tắt, ví dụ "5 tờ, 7 trang, 3 mặt trống bị bỏ qua." Nếu nhiều trang liên tiếp có mực nhưng không có văn bản đọc được, Paperback sẽ nhắc rằng ngôn ngữ OCR có thể không khớp với tài liệu.

Tài liệu được mở sau khi trang đầu tiên đã được đọc, và các trang sau sẽ xuất hiện trong đó khi chúng được đọc, để bạn có thể xem những gì có ở đó trong khi những trang còn lại đang được quét. Trong khi cửa sổ Đang quét đang mở, tài liệu sẽ được cập nhật khoảng mỗi giây; sau khi bạn đóng nó, các trang vẫn đang được đọc sẽ được thêm vào sau khi tất cả xong, để văn bản bên dưới con trỏ của bạn không thay đổi khi bạn đọc, và Paperback sẽ cho bạn biết số trang cuối cùng lúc đó. Cho đến thời điểm đó, bạn không thể lưu hoặc đóng bản quét, và thoát yêu cầu xác nhận trước, vì các trang cuối cùng sẽ bị mất.

Nếu không thể lưu một trang, ví dụ vì đĩa đầy, Paperback sẽ dừng quá trình quét và nói rõ; các trang trước đó là an toàn.

### Khi một trang cần chú ý

Paperback cho bạn biết, bằng lời nói đơn giản, khi có điều gì đó về một trang có vẻ sai:

* Một trang bị lật ngược hoặc lệch hướng sẽ được tự động xoay về đúng hướng, và Paperback sẽ thông báo ngắn gọn, ví dụ "Trang 3 bị lật ngược; đã sửa chữa." Bạn không cần làm gì cả.
* Một trang trống thường là trang được đặt sai mặt. Trên máy quét phẳng, Paperback dừng lại và hỏi: hãy lật trang lại rồi chọn Quét lại, hoặc chọn Bỏ qua để loại trang đó ra. Với khay nạp tài liệu, trang trống được giữ lại và thông báo là có vẻ trống, trừ khi Bỏ qua trang trống đang bật, khi đó trang sẽ bị loại ra và được tính vào số trang bỏ qua.
* Rất ít văn bản, hoặc văn bản chạm vào cạnh của bản quét, có thể có nghĩa là trang không được xếp hàng đúng. Paperback sẽ thông báo nhưng không dừng lại: trên Mặt phẳng, một nút Quét lại sẽ xuất hiện bên cạnh Trang Tiếp Theo. Căn chỉnh trang và chọn Quét lại để quét lại nó tại vị trí của nó, hoặc chỉ cần nhấn Enter để chuyển sang trang tiếp theo. Từ bộ ăn tài liệu nó sẽ cho bạn biết đó là trang nào.

### Lưu những gì bạn đã quét

Một quá trình quét mới là công việc đang diễn ra, được giữ trong thư mục `scans` ở thư mục cài đặt của Paperback cho đến khi bạn lưu nó. Để giữ nó, chọn Tệp > Lưu quá trình quét As và chọn nơi nó được lưu. Nó được lưu dưới dạng lưu trữ sách truyện tranh (`.cbz`) của các hình ảnh trang, mà Paperback và các ứng dụng đọc sách truyện tranh khác có thể mở. Văn bản mà Paperback đã đọc được lưu trữ bên trong lưu trữ, bên cạnh mỗi trang, do đó mở lại nó, thậm chí trên một máy tính khác, sẽ không chạy OCR lại; các ứng dụng đọc sách truyện tranh khác sẽ bỏ qua nó. Sau khi lưu, bản sao đã lưu là bản đang mở trong Paperback.

Để gửi hoặc in một bản quét, hãy chọn loại tệp khác trong Lưu bản quét thành:

* Hình ảnh JPEG (`.jpg`) lưu mỗi trang dưới dạng một hình ảnh. Một trang được lưu dưới tên bạn đặt, còn nhiều trang thì số thứ tự được thêm vào sau tên, chẳng hạn `Receipt 1.jpg` và `Receipt 2.jpg`.
* Tài liệu PDF (`.pdf`) giữ tất cả các trang cùng nhau trong một tệp, mỗi trang có kích thước bằng khổ giấy.

Cả hai chỉ chứa hình ảnh của các trang, không chứa văn bản mà Paperback đã đọc, nên bản quét vẫn mở và vẫn được tính là chưa lưu. Nếu bạn lưu theo một trong hai cách này khi được hỏi về việc đóng bản quét chưa lưu, Paperback sẽ đóng bản quét và xóa nó sau khi tệp được lưu.

Khi bạn đóng một quá trình quét mà bạn chưa lưu, Paperback sẽ hỏi bạn có muốn lưu nó trước không. Nếu bạn chọn Không lưu, quá trình quét sẽ bị xóa.

Paperback không bao giờ xóa một quá trình quét mà bạn không chọn xóa. Một quá trình quét vẫn mở khi bạn thoát sẽ quay trở lại lần tiếp theo nếu Paperback được đặt để mở lại tài liệu của bạn. Nếu không, hoặc nếu nó không được mở lại, Paperback sẽ cho bạn biết khi khởi động có bao nhiêu quá trình quét chưa lưu được tìm thấy từ lần trước và cung cấp để mở chúng: chọn Mở, Xóa (sẽ yêu cầu bạn xác nhận), hoặc Giữ để sau để được hỏi lại lần tới. Nếu Paperback đóng bất ngờ khi thêm một trang, quá trình quét sẽ được sửa chữa khi khởi động tiếp theo: mọi trang đã hoàn thành sẽ được giữ lại, và Paperback sẽ cho bạn biết.

Để lưu chỉ văn bản, hãy sử dụng Tệp > Xuất sang Văn bản thuần hoặc Xuất sang Markdown. Để đọc lại một trang, hãy sử dụng Recognize Current Page (`Ctrl+Shift+R`).

Trên Linux, quét cần SANE: cài đặt `sane-utils` và `sane-airscan` cho các máy quét mạng từ trình quản lý gói của bạn. Nếu SANE không được cài đặt, Paperback sẽ cho bạn biết.

## Các phím tắt

Paperback được thiết kế để sử dụng ưu tiên bàn phím. Dưới đây là các phím tắt hiện tại.

Các phím tắt dưới đây dành cho Windows. Nơi macOS khác, phím tương đương được ghi chú trong dấu ngoặc — chủ yếu vì Ctrl+G, Ctrl+W, và Alt+Left/Right đã được tính trên các quy ước hệ thống hoặc ứng dụng khác trên nền tảng đó.

Các phím tắt dấu câu được đặt tên theo các phím của bàn phím US. Trên bố cục khác, nhấn phím ở vị trí tương tự, bất kể nó được ghi nhãn như thế nào: trên bàn phím Hungary, phím được ghi nhãn `é` hoạt động như `;` và phím được ghi nhãn `á` như `'`, vì vậy `Ctrl+'` có nghĩa là Ctrl và phím `á`. Trên Windows và macOS, các menu hiển thị các phím mà bố cục của riêng bạn sử dụng thay thế, và trên Windows, Tùy chỉnh phím tắt cũng vậy.

### Menu Tệp

* `Ctrl+O`: Mở một tài liệu.
* `Ctrl+L` (macOS: `Cmd+Option+O`): Mở một tài liệu từ liên kết web.
* Quét tài liệu và Lưu quá trình quét không có phím tắt riêng; bạn có thể gán một phím tắt cho chúng trong Tùy chỉnh Phím tắt.
* `Ctrl+F4` (macOS: `Cmd+W`): Đóng tài liệu hiện tại.
* `Ctrl+Shift+F4` (macOS: `Cmd+Shift+W`): Đóng tất cả các tài liệu đang mở.
* `Ctrl+Shift+T`: Mở lại tài liệu được đóng lần cuối.
* `Ctrl+R`: Hiển thị hộp thoại "Tất cả tài liệu" (từ Tài liệu gần đây).
* `Ctrl+Shift+C`: Mở thư mục chứa.
* `Ctrl+Shift+E`: Xuất dữ liệu tài liệu (`.paperback`).
* `Ctrl+Alt+E`: Xuất dấu trang và ghi chú dưới dạng tệp văn bản hoặc HTML có thể đọc được.
* `Ctrl+Shift+I`: Nhập khẩu dữ liệu tài liệu (`.paperback`).
* `Ctrl+E`: Xuất tài liệu hiện tại dưới dạng văn bản thuần túy.
* `Ctrl+Q`: Thoát (chỉ Windows; trên macOS tùy chọn này nằm trong menu ứng dụng).

### Menu Chỉnh sửa

* `Ctrl+F`: Hiển thị hộp thoại Tìm.
* `F3` (macOS: `Cmd+G`): Tìm next.
* `Shift+F3` (macOS: `Cmd+Shift+G`): Tìm trước đó.
* `Alt+F9` (macOS: `Cmd+F9`): Đánh dấu điểm bắt đầu của một lựa chọn, để mọi thứ từ đây đến nơi bạn đến có thể được sao chép cùng một lúc.
* `Alt+F10` (macOS: `Cmd+F10`): Sao chép mọi thứ từ điểm bắt đầu được đánh dấu của lựa chọn đến vị trí hiện tại.
* `Alt+Shift+F9` (macOS: `Cmd+Shift+F9`): Nhảy lại đến điểm bắt đầu được đánh dấu của lựa chọn, giữ dấu tại chỗ.
* `F6`: Mở rộng vùng chọn dần dần theo từ, câu, dòng, đoạn văn, trang và toàn bộ tài liệu. Trên macOS và Linux, bước theo dòng bị bỏ qua, vì nó sẽ chọn cùng đoạn văn bản với bước theo đoạn văn.
* `Shift+F6`: Thu nhỏ vùng chọn tăng dần lại một cấp, khôi phục ranh giới vùng chọn trước đó.
* `Ctrl+F6` (macOS: `Cmd+F6`): Đọc văn bản đang được chọn (chỉ thông báo phần được chọn, chẳng hạn "Đã chọn trang.", "Đã chọn 2 trang." hoặc "Đã chọn tài liệu.", khi vùng chọn là các trang nguyên vẹn hoặc toàn bộ tài liệu).

### Menu Xem

* `F5`: Đọc lại tài liệu hiện tại từ ổ đĩa, hoặc tải xuống lại nếu nó được mở từ một liên kết. Hoạt động cho dù "Automatically reload changed documents" có được bật trong Cài đặt hay không.
* `Ctrl+Alt+W`: Bật/tắt ngắt dòng.
* `F11` (macOS: `Control+Cmd+F`, tức là Control+Command+F): Bật/tắt toàn màn hình.
* `Ctrl+Shift+V`: Mở nội dung hiện tại trong Chế độ xem web.
* `Ctrl+U`: Xem nguồn tài liệu trong một tab mới.

Nếu các chữ cái trong tài liệu văn bản thuần túy, HTML, Markdown hoặc reStructuredText hiển thị sai, hãy chọn bảng mã ký tự mà tài liệu được viết bằng trong Xem > Mở lại với bảng mã. Paperback sẽ đọc lại tài liệu theo bảng mã đó và ghi nhớ bảng mã cho tài liệu đó. Tự động phát hiện sẽ trở lại để Paperback tự xác định.

### Trình đơn Điều hướng

* `Ctrl+T`: Hiển thị mục lục.
* `F7`: Hiển thị danh sách phần tử.
* `Ctrl+G` (macOS: `Cmd+L`): Đi tới dòng.
* `Ctrl+Shift+G` (macOS: `Cmd+Shift+L`): Đi tới phần trăm.
* `Ctrl+P`: Đi đến trang (khi được hỗ trợ bởi tài liệu hiện tại).
* `=`: Thông báo phần trăm đọc hiện tại và trang của bạn, ví dụ: "15%, trang 30". Trang bị bỏ qua đối với các tài liệu không có số trang. Trong sách nói, vị trí bạn đang ở và thời lượng toàn bộ sẽ được thông báo sau, ví dụ: "15%, 1:02:03 của 10:30:00".
* `Alt+Left` (macOS: `Cmd+[`): Quay lại trong lịch sử điều hướng.
* `Alt+Right` (macOS: `Cmd+]`): Tiến lên trong lịch sử điều hướng.
* `[`: Phần trước.
* `]`: Phần tiếp theo.
* `Shift+H`: Tiêu đề trước.
* `H`: Tiêu đề tiếp theo.
* `Shift+1` đến `Shift+6`: Tiêu đề trước ở mức 1-6.
* `1` đến `6`: Tiêu đề tiếp theo ở mức 1-6.
* `Shift+P`: Trang trước.
* `P`: Trang tiếp theo.
* `Shift+K`: Liên kết trước.
* `K`: Liên kết tiếp theo.
* `Shift+G`: Hình ảnh trước.
* `G`: Hình ảnh tiếp theo.
* `Shift+F`: Hình trước.
* `F`: Hình tiếp theo.
* `Shift+T`: Bảng trước.
* `T`: Bảng tiếp theo.
* `Shift+M`: Công thức trước.
* `M`: Công thức tiếp theo.
* `Shift+S`: Dấu phân cách trước.
* `S`: Dấu phân cách tiếp theo.
* `Shift+L`: Danh sách trước.
* `L`: Danh sách tiếp theo.
* `Shift+I`: Mục danh sách trước.
* `I`: Mục danh sách tiếp theo.
* `Shift+,`: Đi tới đầu vùng chứa hiện tại (danh sách hoặc bảng).
* `,`: Đi quá cuối vùng chứa hiện tại (danh sách hoặc bảng).

### Dấu trang menu

* `Ctrl+Shift+B`: Bật/tắt dấu trang tại vị trí lựa chọn/con trỏ hiện tại.
* `Ctrl+Shift+N`: Thêm hoặc chỉnh sửa ghi chú dấu trang tại vị trí lựa chọn/con trỏ hiện tại.
* `Shift+B`: Dấu trang trước đó.
* `B`: Dấu trang tiếp theo.
* `Shift+N`: Ghi chú trước đó.
* `N`: Ghi chú tiếp theo.
* `Ctrl+Shift+W` (macOS: `Control+Shift+W`, tức là phím Control vật lý chứ không phải Cmd): Xem văn bản ghi chú tại vị trí hiện tại.
* `Ctrl+B`: Nhảy đến tất cả dấu trang và ghi chú.
* `Ctrl+Alt+B`: Nhảy đến dấu trang chỉ.
* `Ctrl+Alt+M`: Nhảy đến ghi chú chỉ.
* `/`: Đặt dấu trang tạm thời của bạn.
* `\`: Nhảy đến dấu trang tạm thời của bạn.

### Menu Âm Thanh

* `Ctrl+Space` (macOS: `Control+Space`, tức là phím Control vật lý, vì Cmd+Space mở Spotlight): Phát/tạm dừng lời tường thuật âm thanh.
* `Ctrl+J`: Chuyển đến một thời điểm trong bản ghi âm. Nhập theo dạng `1:23:45`, `23:45` hoặc `45` giây, hoặc đặt `+` hoặc `-` ở phía trước để di chuyển từ vị trí hiện tại, ví dụ `+5:00`. Hộp thoại hiển thị bạn đã nghe đến đâu và sách dài bao lâu.
* `Shift+=`: Cho biết bạn đã tiến được bao xa trong chương này và còn lại bao nhiêu, ví dụ "Chương 3, 4:10 của 12:00, 7:50 còn lại". Trong một cuốn sách không có âm thanh được ghi âm, phần trăm tiến trong chương và số từ còn lại trong đó, ví dụ "Chương 3, 42%, 1850 từ còn lại".
* `'`: Tua nhanh lời tường thuật âm thanh.
* `;`: Tua lùi lời tường thuật âm thanh.
* `Shift+'`: Tăng mức tua nhanh âm thanh.
* `Shift+;`: Giảm mức tua nhanh âm thanh.
* `Ctrl+Shift+.`: Tăng tốc độ lời tường thuật âm thanh.
* `Ctrl+Shift+,`: Giảm tốc độ lời tường thuật âm thanh.
* `Ctrl+'`: Tăng âm lượng lời tường thuật âm thanh.
* `Ctrl+;`: Giảm âm lượng lời tường thuật âm thanh.

### Công cụ menu

* `Ctrl+W` (macOS: `Control+W`, tức là phím Control vật lý chứ không phải Cmd): Hiển thị số từ cho tài liệu hiện tại.
* `Ctrl+I`: Hiển thị thông tin tài liệu.
* `Ctrl+Shift+O`: Nhận dạng một loạt trang PDF được quét bằng OCR.
* `Ctrl+Shift+R`: Nhận dạng trang PDF hoặc sách truyện tranh mà con trỏ đang ở trên bằng OCR, thay thế bất kỳ văn bản nào nó đã có.
* `Ctrl+Shift+S`: Bật tắt bộ hẹn giờ ngủ.
* `Ctrl+,`: Mở Cài đặt (macOS: trong menu ứng dụng).

### Trợ giúp menu

* `Ctrl+F1`: Hiển thị hộp thoại About.
* `F1`: Xem trợ giúp trong trình duyệt mặc định của bạn.
* `Shift+F1`: Xem trợ giúp trong Paperback.
* `Ctrl+Shift+U`: Kiểm tra cập nhật.
* `Ctrl+D`: Mở trang quyên góp trong trình duyệt mặc định của bạn.

### Additional document-view keys

* `Delete` / `Numpad Delete` trên điều khiển tab: Đóng tab tài liệu được chọn.
* `Ctrl+1` đến `Ctrl+9` (macOS: `Cmd+1` đến `Cmd+9`) trong văn bản tài liệu hoặc trên điều khiển tab: Điều hướng đến chín tài liệu mở đầu tiên, theo thứ tự chúng được mở.
* `Ctrl+Tab` và `Ctrl+Shift+Tab`: Điều hướng đến tài liệu mở tiếp theo hoặc trước đó, quấn quanh ở mỗi đầu.
* `Enter` hoặc `Space` trong văn bản tài liệu: Theo dõi một liên kết hoặc mở một chế độ xem bảng hoặc công thức tại con trỏ.
* `Enter` trên một trang PDF được quét: Nhận dạng trang bằng OCR.
* `Enter` trên một hình ảnh không phải là liên kết: Hiển thị văn bản được nhận dạng trong hình ảnh, trong một chế độ xem mà `Escape` đóng. Hình ảnh chính nó được để nguyên, và văn bản của tài liệu không được thay đổi.
* `Shift+F10` hoặc phím Menu/Application trong văn bản tài liệu: Mở menu ngữ cảnh. Trên một hình ảnh trong PDF, EPUB, HTML, Markdown, CHM, FB2 hoặc sách truyện tranh, menu này cũng có tùy chọn lưu hình ảnh vào một tệp, và trên Windows và macOS có tùy chọn đọc văn bản trong hình ảnh, đây là cách để đọc một hình ảnh cũng là một liên kết.

## Cập nhật

Paperback kiểm tra cập nhật khi khởi động, trừ khi bạn tắt tùy chọn đó trên tab Chung của Cài đặt. Nếu bạn từ chối một bản cập nhật, Paperback sẽ đợi 12 giờ rồi mới hỏi lại khi khởi động. Trên cùng tab đó, bạn có thể đổi thành 1 giờ hoặc 1 ngày, hoặc để Paperback hỏi vào lần khởi động tiếp theo. Kiểm tra cập nhật trong menu Trợ giúp luôn kiểm tra ngay lập tức.

## Scribe for Documents

Scribe for Documents là dịch vụ trực tuyến của Pneuma Solutions để làm cho tài liệu dễ tiếp cận: nó đọc các trang được quét và mô tả hình ảnh. Trên Windows và macOS, Paperback có thể gửi một tài liệu tới nó và đọc những gì được trả về. Bạn cần một tài khoản Scribe, và việc chuyển đổi sử dụng một trong những trang Scribe của bạn cho mỗi trang của tài liệu.

* **Đang đăng nhập:** trên tab Scribe của Cài đặt, Đăng nhập mở trình duyệt của bạn. Đăng nhập ở đó, sau đó quay lại Paperback. Tab sau đó hiển thị tài khoản của bạn và bạn còn lại bao nhiêu trang, và Quản lý tài khoản mở tài khoản của bạn trên trang web Scribe. Paperback giữ lại thông tin đăng nhập trong Credential Manager trên Windows và trong Keychain trên macOS, và Đăng xuất sẽ xóa nó.
* **Giá trị mặc định chuyển đổi:** tab Scribe cũng đặt giá trị mặc định của tài khoản bạn cho các chuyển đổi mới: ngôn ngữ và phương ngữ, giọng nói, giới tính và tốc độ nói của nó, và bảng braille và số ô trên mỗi dòng. Trang web và ứng dụng Scribe chia sẻ các giá trị mặc định này. Chúng được lưu khi bạn chọn Được rồi.
* **Dịch vụ > Scribe > Chuyển đổi tài liệu** chuyển đổi tài liệu đang mở, hoặc tài liệu khác mà bạn chọn. Trước khi bắt đầu, Paperback cho biết nó sẽ sử dụng bao nhiêu trang và bạn còn lại bao nhiêu. Nếu bạn không có đủ, Scribe sẽ chuyển đổi một bản xem trước miễn phí của các trang đầu tiên. Bản chuyển đổi được điền dần khi Scribe gửi các trang, vì vậy bạn có thể bắt đầu đọc trước khi hoàn thành. Với tệp PDF, thanh trạng thái hiển thị mức đã chuyển đổi được bao nhiêu. Bản chuyển đổi của tài liệu đang mở sẽ xuất hiện trong tab của tài liệu đó.
* **Dịch vụ > Scribe > Tài liệu của tôi** liệt kê các tài liệu trong tài khoản Scribe của bạn, để mở lại một tài liệu, lưu nó thành tệp, hoặc di chuyển nó vào thùng rác. "Lưu thành" lưu dưới dạng sách EPUB, tài liệu Word, tệp PDF, trang web, tệp Braille, sách nói DAISY, âm thanh MP3 hoặc sách MOBI, rồi đề nghị mở tệp đó. Việc tạo tệp có thể mất một lúc. Nếu bạn hủy, Scribe vẫn tiếp tục, và khi chọn "Lưu thành" lần nữa, quá trình sẽ được tiếp tục từ chỗ đó. Scribe xóa vĩnh viễn một tài liệu trong thùng rác sau 7 ngày.

Paperback không giữ bản sao của bản chuyển đổi: nó vẫn ở trong tài khoản Scribe của bạn. Để giữ vị trí đọc và dấu trang trong đó, hãy lưu nó thành tệp và đọc tệp đó.

## iOS và Android

Các ứng dụng iOS và Android sử dụng cùng một công cụ đọc như phiên bản desktop, vì vậy chúng có thể mở các định dạng tương tự và ghi nhớ vị trí của bạn theo cách tương tự. Chúng được xây dựng để sử dụng với VoiceOver trên iOS và TalkBack trên Android.

### Mở tài liệu

* Sử dụng nút Open Book, hoặc mở một tài liệu từ ứng dụng Files hoặc ứng dụng khác và chọn Paperback.
* Khi chưa mở tài liệu nào, Try a Sample Book sẽ mở cuốn *Alice's Adventures in Wonderland* có minh họa đi kèm với ứng dụng. Trên iOS, cuốn sách được lưu trong thư mục của Paperback trong ứng dụng Files, nên bạn có thể xóa nó ở đó.
* Trên Android, bạn có thể bật trình duyệt tệp trong ứng dụng trong Settings. Nó cần quyền All Files Access và mở các tệp lớn ngay lập tức thay vì sao chép chúng trước.
* Nhấn giữ nút Open Book, hoặc sử dụng các hành động trình đọc màn hình của nút, để nhập hoặc xuất dữ liệu tài liệu (`.paperback`), các tệp giống như ứng dụng trên máy tính để bàn sử dụng. Trên iOS, chúng cũng mở Tài liệu gần đây, còn trên Android, chúng cũng mở một tài liệu từ liên kết web.

### Đọc và nghe

Mỗi ứng dụng có hai cách để đọc một tài liệu. Ở chế độ văn bản, bạn đọc văn bản bằng trình đọc màn hình của mình. Ở chế độ Đọc to, Paperback sẽ đọc văn bản cho bạn bằng giọng nói bạn chọn trong Cài đặt, và tiếp tục chạy ở chế độ nền và từ màn hình khóa. Công tắc Nghe và Đọc dưới các tab dùng để chuyển giữa hai chế độ.

Các sách nói, như DAISY, M4B và sách MP3, sẽ phát bản ghi âm của riêng chúng thay thế.

Ở chế độ Đọc to, tên chương bạn đang đọc được nêu ở đầu màn hình, và thanh trượt Tiến độ đọc sách cho biết bạn đã đọc được bao xa trong cuốn sách. Vuốt lên hoặc xuống trên đó, hoặc kéo nó, để di chuyển qua cuốn sách từng phần trăm một, hoặc qua bản ghi âm trong sách nói. Trên Android, Show Chapter Progress dưới thanh trượt cho biết bạn đã đọc được bao xa trong chương và còn lại bao nhiêu từ của chương, ví dụ "Chương 3, 42%, 1.850 từ còn lại". Trong một sách nói, nó hiển thị thời gian, ví dụ "Chương 3, 4:10 trên 12:00, 7:50 còn lại". Chạm vào nó lần nữa để ẩn nó.

### Thanh đọc

Thanh ở cuối cùng của màn hình có, từ trái sang phải:

* Đơn vị điều hướng, chẳng hạn như đoạn, tiêu đề, trang hoặc liên kết. Vuốt lên hoặc xuống để thay đổi nó.
* Các nút Trước, Chơi và Tiếp theo. Trước và Tiếp theo di chuyển theo đơn vị điều hướng.
* Tốc độ phát âm. Vuốt lên hoặc xuống để thay đổi tốc độ Paperback đọc.

Bạn cũng có thể vuốt lên hoặc xuống trên nút Chơi để di chuyển theo đơn vị điều hướng, mà không cần đến các nút Trước và Tiếp theo. Nếu đó là tất cả những gì bạn sử dụng, cài đặt Ẩn các nút Trước và Tiếp theo sẽ loại bỏ chúng khỏi màn hình đọc của bạn. Cài đặt Vuốt lên di chuyển về phía trước sẽ chọn hướng mà vuốt sẽ đi.

### Dấu trang và ghi chú

Nút Dấu trang ở đầu màn hình đánh dấu vị trí của bạn. Chạm vào nó để đánh dấu đoạn bạn đang ở, và chạm lại để gỡ bỏ dấu trang. Trình đọc màn hình của bạn sẽ nói Selected khi đoạn đó đã có một dấu trang. Gỡ bỏ dấu trang có ghi chú sẽ hỏi trước.

* Ở chế độ Đọc to, dấu trang đặt ở đầu đoạn đang được đọc, do đó quay lại sẽ đọc lại đoạn đó từ đầu. Ở chế độ văn bản, nó đặt trên đoạn bạn đang ở.
* Trong sách âm thanh không có văn bản, như sách MP3, dấu trang giữ lại thời gian chính xác thay vào đó, như nó làm trên máy tính để bàn.
* Nhấn giữ nút Dấu trang hoặc sử dụng các hành động trình đọc màn hình của nó để thêm hoặc chỉnh sửa ghi chú, hoặc mở danh sách Dấu trang. Khi bạn viết ghi chú, việc đọc sẽ tạm dừng và bắt đầu lại khi bạn đóng ghi chú.
* Ở chế độ Đọc to, ghi chú của một đoạn hiển thị dưới nó. Chạm vào ghi chú để chỉnh sửa nó.
* Ở chế độ văn bản, mỗi đoạn có các hành động trình đọc màn hình để thêm hoặc gỡ bỏ dấu trang và để thêm hoặc chỉnh sửa ghi chú. Trên iOS, một đoạn có dấu trang sẽ nói Bookmark hoặc ghi chú của nó sau văn bản của nó, và bộ xoay Dấu trang sẽ di chuyển giữa chúng.
* **Dấu trang** trong menu Các tùy chọn khác liệt kê tất cả dấu trang và ghi chú, với Tất cả, Dấu trang và Ghi chú để lọc chúng. Nó mở ở cái gần nhất nơi bạn đang ở. Chọn một để đi đến nó. Vuốt trên dấu trang trên iOS hoặc nhấn giữ trên Android, hoặc sử dụng các hành động trình đọc màn hình, để chỉnh sửa ghi chú hoặc xóa nó.
* Khi một tài liệu có dấu trang, Bookmark tham gia các đơn vị điều hướng trên thanh đọc, do đó trước và tiếp theo di chuyển giữa chúng.

Dấu trang và ghi chú là những cái mà máy tính để bàn sử dụng, do đó chúng di chuyển giữa chúng trong tệp `.paperback` của tài liệu.

### Các tùy chọn khác

Menu Thêm tùy chọn là nơi chứa mọi thứ khác, được nhóm thành Điều hướng và Cuốn sách này. Một số mục hoạt động hơi khác nhau trên mỗi ứng dụng.

* **Đọc to (Android, trong Đọc):** bắt đầu và tạm dừng việc đọc to mà không rời khỏi Đọc.
* **Mục lục:** các chương của sách, được mở tại chương bạn đang đọc. Chọn một chương để chuyển thẳng đến nó. Các mục có chương con có thể được mở rộng và thu gọn bằng các hành động của trình đọc màn hình.
* **Dấu trang:** các dấu trang và ghi chú của bạn trong tài liệu này, được mô tả ở trên.
* **Thành phần:** danh sách các tiêu đề hoặc liên kết của tài liệu. Chuyển đổi giữa hai loại bằng bộ chọn Loại trên iOS hoặc các tab trên Android, sau đó chọn một để chuyển đến nó.
* **Tìm:** nhập những gì bạn muốn tìm, hoặc chọn một tìm kiếm trước đó từ Lịch sử tìm kiếm, và chọn xem có khớp chữ hoa chữ thường, khớp toàn bộ từ hoặc sử dụng biểu thức chính quy. Tìm từ trước và Tìm từ tiếp theo nhảy đến một kết quả khớp và cho biết nó hạ cánh ở đâu, và Tìm vẫn mở để bạn có thể tiếp tục. Ở chế độ đọc to, Tìm cũng xuất hiện như một đơn vị điều hướng trên thanh đọc, vì vậy bạn có thể bước qua các kết quả khớp từ đó. **Stop reading after search matches** trong Cài đặt dưới Text to Speech được bật theo mặc định và dừng sau khi đọc đoạn chứa một kết quả khớp. Tắt nó để tiếp tục đọc từ kết quả khớp trong khi các điều khiển trước và tiếp theo của thanh đọc vẫn điều hướng bằng Tìm.
* **Chuyển đến:** nhảy đến một dòng, một trang hoặc một tỷ lệ phần trăm qua tài liệu. Chọn loại nào bằng bộ chọn Chế độ.
* **Tài liệu gần đây** (trên iOS, khi nhấn giữ nút Open Book; khi chưa mở tài liệu nào, một vài tài liệu gần nhất cũng có trên màn hình chính)**:** mọi tài liệu bạn đã mở, mỗi tài liệu được đánh dấu là hiện đang mở, đã đóng hoặc tệp bị mất. Mỗi tài liệu có hai hành động trình đọc màn hình: Xóa loại bỏ nó khỏi danh sách, và Định vị cho phép bạn tìm một tài liệu có tệp đã được di chuyển. Xóa Tài liệu gần đây làm trống danh sách mà không xóa bất kỳ tài liệu nào.
* **Đóng tất cả** (trên iOS, nhấn giữ hoặc dùng hành động trình đọc màn hình trên bất kỳ tab nào, khi có nhiều hơn một tài liệu đang mở)**:** đóng mọi tài liệu đang mở.
* **Reopen with Encoding** (Android, trong tài liệu văn bản thuần túy, HTML, Markdown và reStructuredText)**:** đọc lại tài liệu bằng bảng mã ký tự bạn chọn, dành cho tài liệu có chữ bị hiển thị sai, và ghi nhớ lựa chọn đó cho tài liệu ấy.
* **Thông tin tài liệu:** tiêu đề, tác giả, tên tệp, mức độ tiến triển của bạn qua tài liệu, và số từ, dòng và ký tự. Đối với một cuốn sách âm thanh, nó cũng hiển thị bao nhiêu tệp nó có và, khi Paperback có thể xác định, chúng chạy bao lâu tính theo tổng thời gian và trung bình.
* **Xuất:** lưu tài liệu dưới dạng văn bản thuần túy, HTML hoặc Markdown.
* **Hẹn giờ ngủ:** dừng đọc sau 5, 10, 15, 30, 45 hoặc 60 phút, hoặc một thời gian của riêng bạn. Mở lại nó trong khi nó chạy để xem còn bao lâu nữa hoặc để hủy nó.
* **Trợ giúp:** mở tệp readme này.
* **Cài đặt:**
    * **Text to speech:** giọng nói, tốc độ nói và cao độ, nút Phát Mẫu để nghe chúng, và khoảng tạm dừng giữa các đoạn. Android cũng cho phép bạn chọn công cụ nói. Trên iOS, đây cũng là nơi từ điển nói: các quy tắc thay đổi cách phát âm các từ, cho mọi giọng hoặc chỉ một số giọng.
* **Khả năng đọc:** kích thước văn bản, khoảng cách dòng, khoảng cách đoạn văn, căn chỉnh, văn bản độ tương phản cao, phông chữ có chân, và Trang giấy màu ấm được bật theo mặc định. iOS cũng có giao diện sáng và tối. Cả hai ứng dụng đều vẽ các hình ảnh của sách trong Đọc, nơi trình đọc màn hình của bạn vẫn đọc phần mô tả của chúng.
    * **Hành vi:** có hay không mở lại tài liệu của bạn khi ứng dụng khởi động, cách vuốt trên nút phát di chuyển theo hướng nào, và có hay không ẩn các nút trước và tiếp theo. Android cũng có trình duyệt tệp trong ứng dụng ở đây.

### Bàn phím và tai nghe

Trên bàn phím, các phím tắt trên máy tính để mở sách, tài liệu gần đây, Tìm, Chuyển đến, mục lục, số từ (trên Android), thông tin tài liệu, xuất và hẹn giờ tắt đều hoạt động, sử dụng `Cmd` thay cho `Ctrl` trên iOS. Các phím chữ cái đơn để di chuyển theo tiêu đề, trang, liên kết và các mục khác cũng vậy, và `Space` phát và tạm dừng. Các phím dấu trang cũng khớp với máy tính để bàn: `B` và `Shift+B` di chuyển đến dấu trang tiếp theo và trước đó, `N` và `Shift+N` di chuyển đến ghi chú tiếp theo và trước đó, `Ctrl+Shift+B` thêm hoặc gỡ bỏ dấu trang, `Ctrl+Shift+N` thêm hoặc chỉnh sửa ghi chú, và `Ctrl+B` mở danh sách Dấu trang. Trên iOS, các phím chữ cái đơn chỉ tiếp cận Paperback khi tính năng Quick Nav chữ cái đơn của VoiceOver bị tắt.

Trên Android, nút tai nghe chơi và tạm dừng bằng một lần nhấn, chuyển tiếp với hai lần và quay lại với ba lần.

## Các ngôn ngữ được hỗ trợ

Paperback được dịch sang nhiều ngôn ngữ khác nhau, và ngày càng có thêm nhiều ngôn ngữ được bổ sung. Danh sách đầy đủ như sau.

Để tìm hiểu cách đóng góp, vui lòng đọc [Hướng dẫn dịch của chúng tôi](translating.md).

* Bosnian
* Czech
* Dutch
* Finnish
* French
* German
* Hungarian
* Japanese
* Polish
* Portuguese (Brazil)
* Russian
* Simplified Chinese
* Serbian
* Spanish
* Ukrainian
* Vietnamese

## Lời cảm ơn

### Phát triển
* Quin Gillespie: nhà phát triển chính và người sáng lập dự án.
* Aryan Choudhary: người đóng góp chính.

### Những người quyên góp
Những người dưới đây đã quyên góp cho sự phát triển của Bìa mềm. Nếu bạn quyên góp, tên của bạn sẽ không được tự động thêm vào đây, tôi chỉ thêm những người muốn công khai quyên góp của họ.

Ghi chú: Tôi coi một người bảo trợ công khai trên GitHub là điều kiện để tự động được thêm vào danh sách này.

* Alex Hall
* Brandon McGinty
* Brian Hartgen
* Debbie Yuille
* Devin Prater
* Felix Steindorff
* Hamish Mackenzie
* James Scholes
* Jayson Smith
* Jonathan Rodriguez
* Jonathan Schuster
* Keao Wright
* Michael Marshall
* Pratik Patel
* Roberto Perez
* Sean Randall
* Timothy Wynn
* Tyler Rodick

## Nhật ký thay đổi

[Nhật ký thay đổi](https://paperback.dev/changelog-vi.html) liệt kê những điểm mới trong từng phiên bản.
