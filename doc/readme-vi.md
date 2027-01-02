<!-- machine-translated from doc/readme.md (source-hash: d86cceecefa7505d; sections: dac496c9,e2725f20,105e592c,0866bac8,7e568c6e,022141e0,b7f93f8c,899c0816,b17aa0a9,0136544f,2671102b,7e5b8f6f,6c77e381,cc45f088,9e2ee66c,19306b0d,173d3ab6,2d4a0ff2,8de6fa85,e9860ee8,32398ebd); please review and edit as needed -->

# Paperback - version 1.3

## Giới thiệu

Paperback mở sách điện tử, tài liệu và sách nói, với hơn ba mươi định dạng. Mỗi tài liệu có tab riêng, và bạn di chuyển, tìm kiếm và đặt dấu trang cho tất cả bằng cùng một bộ lệnh. Paperback cũng có thể đọc to cho bạn nghe, đồng thời quét giấy và chuyển thành văn bản. Ứng dụng hoạt động đầy đủ với trình đọc màn hình, và nếu bạn đọc bằng mắt, bạn có thể thay đổi phông chữ, màu sắc và khoảng cách.

Tôi tạo ra nó vì tôi cần một ứng dụng khác nhau cho mỗi thứ tôi đọc. Hồi đại học, các giáo sư gửi tệp PowerPoint và Word, tệp PDF của tôi mở trong trình duyệt web, còn sách của tôi chủ yếu là EPUB, vốn lại cần một ứng dụng khác nữa. Tôi bị mù, nên mỗi lần như vậy lại là một bộ lệnh khác phải học. Một mùa hè nọ, tôi ngồi xuống để thử làm một thứ tốt hơn trong vài ngày, và nó trở thành trình đọc mà tôi mong muốn. Nếu một cuốn sách không mở đúng trong Paperback, hãy [gửi nó cho tôi](https://paperback.dev/support), và tôi sẽ sửa.

## Bắt đầu

### Cài đặt Paperback

Tải Paperback từ [paperback.dev/downloads](https://paperback.dev/downloads). Ứng dụng miễn phí trên Windows 10 trở lên, macOS 15 trở lên và hầu hết các hệ thống Linux.

* Trên Windows, hãy chạy trình cài đặt. Trình cài đặt sẽ hỏi bạn có muốn đặt Paperback làm ứng dụng mặc định cho sách EPUB và tệp PDF hay không. Nếu Windows cảnh báo rằng không nhận dạng được ứng dụng, hãy chọn "More info", sau đó chọn "Run anyway".
* Trên macOS, mở tệp `.dmg` và kéo Paperback vào thư mục Applications của bạn.
* Trên Linux, tải xuống AppImage, đặt quyền thực thi cho tệp rồi chạy. Lần đầu tiên, ứng dụng sẽ hỏi những câu hỏi giống như trình cài đặt trên Windows.

Ngoài ra còn có phiên bản di động, bạn có thể lưu trên ổ USB. Giải nén tệp `.zip` trên Windows, hoặc tệp `.tar.gz` trên Linux, rồi chạy Paperback từ thư mục đó. Cài đặt, vị trí đọc và dấu trang của bạn đều được lưu cùng trong thư mục đó. Đừng đặt phiên bản này trong Program Files, vì Paperback không thể lưu bất cứ thứ gì ở đó.

### Mở cuốn sách đầu tiên của bạn

Nhấn `Ctrl+O`, chọn một tệp, rồi bắt đầu đọc bằng các phím mũi tên hoặc lệnh đọc tất cả của trình đọc màn hình. Trên máy Mac, hãy dùng `Cmd` ở mọi nơi hướng dẫn này ghi `Ctrl`, trừ khi có ghi khác.

Paperback luôn ghi nhớ vị trí bạn đã dừng lại và mở lại những gì bạn đang mở vào lần khởi động tiếp theo. Nếu bạn muốn ứng dụng khởi động ở trạng thái trống, hãy tắt "Restore previously opened documents on startup" trên tab Chung của Cài đặt.

Bạn có thể mở bao nhiêu tài liệu tùy ý, mỗi tài liệu nằm trong một tab riêng. `Ctrl+Tab` chuyển qua lại giữa các tab, và `Ctrl+R` liệt kê mọi tài liệu bạn từng mở.

### Mười phím nên học đầu tiên

Nhiều phím tắt của Paperback là các chữ cái đơn, giống như những phím mà trình đọc màn hình của bạn dùng trên trang web. Mười phím này sẽ giúp bạn đọc hầu hết các cuốn sách, còn các phím còn lại được liệt kê trong phần [Phím tắt](#keyboard-shortcuts):

* `Ctrl+T` mở mục lục.
* `H` chuyển đến tiêu đề tiếp theo.
* `]` chuyển đến phần tiếp theo, trong hầu hết sách EPUB là chương tiếp theo.
* `K` chuyển đến liên kết tiếp theo, và `Enter` mở liên kết đó.
* `Alt+Left` (`Cmd+[` trên macOS) quay lại vị trí bạn ở trước khi mở một liên kết hoặc nhảy đến nơi khác.
* `Ctrl+F` tìm văn bản, và `F3` (`Cmd+G` trên macOS) tìm lại.
* `=` cho bạn biết bạn đã đọc đến đâu trong cuốn sách.
* `Ctrl+Shift+B` đặt dấu trang.
* `Ctrl+Space` (`Control+Space` trên macOS) đọc to cuốn sách, hoặc phát nếu đó là sách nói.
* `Ctrl+F4` (`Cmd+W` trên macOS) đóng cuốn sách.

Thêm `Shift` vào một chữ cái để đi theo hướng ngược lại. Với các phần, phím đó là `[`.

Nếu bạn nghe thấy một thông báo như "Không có tiêu đề.", nghĩa là cuốn sách không có tiêu đề nào. Nhiều sách như vậy.

Bạn có thể thay đổi mọi phím tắt trong Paperback bằng Tùy chỉnh phím tắt, trên tab Chung của Cài đặt.

## Tìm hướng đi trong Paperback

### Di chuyển theo chữ cái

Các chữ cái này chuyển đến mục tiếp theo cùng loại, và khi kèm `Shift`, chuyển đến mục trước đó:

* `H` cho tiêu đề, hoặc `1` đến `6` cho tiêu đề ở cấp tương ứng.
* `K` cho liên kết.
* `P` cho trang.
* `L` cho danh sách, và `I` cho mục danh sách.
* `T` cho bảng.
* `G` cho hình ảnh, và `F` cho hình minh họa.
* `M` cho công thức.
* `S` cho dấu phân cách.

`]` và `[` chuyển đến phần tiếp theo và phần trước đó. Trong danh sách hoặc bảng, `,` đưa bạn đến sau phần cuối của nó, và `Shift+,` đưa bạn đến phần đầu.

Paperback dừng ở mục cuối cùng của mỗi loại. Nếu bạn muốn Paperback bắt đầu lại từ đầu tài liệu, hãy bật "Điều hướng xoay vòng" trên tab Đọc của Cài đặt.

### Liên kết, bảng và công thức

`Enter` mở liên kết, đồng thời mở bảng hoặc công thức trong một cửa sổ riêng, nơi các lệnh về bảng và toán của trình đọc màn hình của bạn hoạt động. Liên kết web sẽ mở trong trình duyệt của bạn.

`Alt+Left` (`Cmd+[` trên macOS) đưa bạn quay lại sau khi mở một liên kết, và `Alt+Right` (`Cmd+]` trên macOS) tiến tới lần nữa.

### Mục lục và danh sách phần tử

`Ctrl+T` mở mục lục, tại chương bạn đang đọc. Tài liệu HTML và Markdown không có mục lục, nên Paperback tạo một mục lục từ các tiêu đề của chúng.

`F7` liệt kê tất cả tiêu đề, liên kết, trang, bảng hoặc danh sách trong tài liệu. Chọn loại cần liệt kê bằng Xem. Đây là cách nhanh nhất để tìm một liên kết khi bạn chỉ nhớ nội dung của nó.

### Chuyển đến một trang, dòng hoặc phần trăm

* `Ctrl+P` chuyển đến một trang.
* `Ctrl+G` (`Cmd+L` trên macOS) chuyển đến một dòng.
* `Ctrl+Shift+G` (`Cmd+Shift+L` trên macOS) chuyển đến một phần trăm.

Số trang lấy từ tài liệu, vì vậy nhiều sách điện tử không có số trang nào.

### Tìm

`Ctrl+F` mở Tìm, còn `F3` và `Shift+F3` (`Cmd+G` và `Cmd+Shift+G` trên macOS) chuyển đến kết quả khớp tiếp theo và trước đó mà không cần mở lại. Nhấn mũi tên xuống trong hộp tìm kiếm để xem các lần tìm kiếm trước đó của bạn.

Tìm tất cả liệt kê mọi dòng có kết quả khớp. Chọn một dòng và nhấn `Enter` để chuyển đến dòng đó.

Bạn có thể phân biệt chữ hoa/thường, khớp toàn bộ từ hoặc dùng biểu thức chính quy. Paperback sẽ chọn phần tìm thấy. Nếu bạn muốn nó chỉ di chuyển con trỏ đến đó, hãy tắt "Highlight found text" trên tab Đọc của Cài đặt.

### Chọn và sao chép

Tất cả các phím chọn thông thường đều hoạt động, và `F6` chọn thêm một phạm vi mỗi lần bạn nhấn: từ, rồi đến câu, dòng, đoạn văn, trang và toàn bộ tài liệu. `Shift+F6` quay lại một bước, và `Ctrl+F6` đọc phần đang chọn.

Với một đoạn dài, hãy nhấn `Alt+F9` (`Cmd+F9` trên macOS) tại vị trí bắt đầu, di chuyển đến vị trí kết thúc, rồi nhấn `Alt+F10` (`Cmd+F10` trên macOS) để sao chép mọi thứ ở giữa.

## Dấu trang và ghi chú

### Đặt dấu trang

Nhấn `Ctrl+Shift+B` để đặt dấu trang tại vị trí của bạn. Nếu bạn chọn một đoạn văn bản trước, dấu trang chỉ bao phủ đoạn văn bản đó. Trong sách nói không có văn bản, dấu trang sẽ giữ đúng thời điểm.

Để xóa dấu trang, nhấn `B` hoặc `Shift+B` cho đến khi bạn đến đúng dấu trang đó, rồi nhấn `Ctrl+Shift+B` một lần nữa. Nếu dấu trang nằm trên văn bản đã chọn, hãy xóa nó khỏi danh sách dấu trang.

### Thêm ghi chú

`Ctrl+Shift+N` đặt một dấu trang kèm ghi chú. Nếu đã có dấu trang tại vị trí của bạn, phím này sẽ thêm ghi chú vào dấu trang đó, hoặc cho phép bạn chỉnh sửa ghi chú hiện có. `Ctrl+Shift+W` (`Control+Shift+W` trên macOS) mở ghi chú trong cửa sổ riêng, rất tiện cho những ghi chú dài.

### Quay lại các dấu trang

`B` và `Shift+B` di chuyển qua các dấu trang của bạn, còn `N` và `Shift+N` di chuyển qua những dấu trang có ghi chú. Paperback đọc ghi chú trước, rồi đến dòng chứa ghi chú đó.

`Ctrl+B` liệt kê tất cả dấu trang, bắt đầu từ dấu trang gần bạn nhất. Nhấn `Enter` để nhảy đến một dấu trang, hoặc `Delete` để xóa dấu trang đó. Bạn cũng có thể chỉnh sửa ghi chú từ đây. `Ctrl+Alt+B` mở cùng danh sách đó nhưng chỉ có các dấu trang thông thường, và `Ctrl+Alt+M` chỉ có các ghi chú.

Một âm thanh sẽ phát khi bạn di chuyển đến một dấu trang, và một âm thanh khác cho ghi chú. Trên Windows, âm thanh cũng có thể phát bất cứ khi nào có dấu trang ở bất kỳ đâu trong từ, dòng hoặc đoạn văn mà bạn vừa di chuyển đến. Thay đổi điều này, hoặc tắt các âm thanh, bằng tùy chọn "Bookmark and note sounds" trong tab Âm thanh của Cài đặt.

### Dấu trang tạm thời

Đôi khi bạn chỉ muốn đi kiểm tra một điều gì đó mà không làm mất vị trí hiện tại, và một dấu trang thực sự có vẻ quá mức cần thiết. Nhấn `/` để đặt dấu trang tạm thời, cứ di chuyển xa tùy ý, rồi nhấn `\` để quay lại ngay. Mỗi tài liệu có một dấu trang tạm thời, và dấu trang này vẫn còn sau khi bạn khởi động lại Paperback.

### Xuất và nhập

`Ctrl+Shift+E` lưu dấu trang, ghi chú và vị trí đọc của bạn vào một tệp `.paperback`, còn `Ctrl+Shift+I` nhập một tệp như vậy. Các ứng dụng trên điện thoại dùng cùng loại tệp này. Nếu có một tệp `.paperback` cùng tên nằm cạnh sách, Paperback sẽ đề nghị nhập tệp đó khi bạn mở sách. Việc nhập sẽ thay thế các dấu trang bạn đang có trong cuốn sách đó.

`Ctrl+Alt+E` lưu dấu trang và ghi chú của bạn thành một tệp văn bản hoặc HTML để bạn đọc hoặc gửi cho người khác.

## Nghe

Paperback có thể đọc bất kỳ tài liệu nào cho bạn và cũng phát được sách nói. `Ctrl+Space` (`Control+Space` trên macOS) bắt đầu và dừng cả hai.

### Đọc to

Nhấn `Ctrl+Space`, và Paperback sẽ bắt đầu đọc từ vị trí con trỏ. Tính năng này hoạt động trên Windows và macOS, nhưng chưa hoạt động trên Linux.

Con trỏ di chuyển theo phần đang đọc, và nếu bạn di chuyển con trỏ, việc đọc sẽ tiếp tục từ vị trí đó. Bạn có thể nhấn `H` hoặc dùng Tìm ngay giữa một câu rồi tiếp tục lắng nghe.

* `'` nhảy đến đoạn văn tiếp theo, và `;` quay lại một đoạn văn.
* `Ctrl+Shift+.` đọc nhanh hơn, và `Ctrl+Shift+,` đọc chậm hơn.
* `Ctrl+'` làm âm lượng to hơn, và `Ctrl+;` làm âm lượng nhỏ hơn.

Trên Windows, các nút phát, tạm dừng và bỏ qua trên tai nghe hoặc bàn phím cũng hoạt động. Việc đọc sẽ dừng khi bạn chuyển sang tài liệu khác.

### Chọn giọng nói

Giọng nói nằm trong nhóm Đọc to trên tab Âm thanh của Cài đặt, cùng với tốc độ và cao độ của chúng. Phát mẫu cho phép bạn nghe thử giọng đã chọn. Bạn cũng có thể thêm khoảng dừng tối đa một giây sau mỗi đoạn văn.

Trên Windows, còn có một danh sách công cụ đọc:

* OneCore là mặc định, và có các giọng nói đi kèm với Windows.
* SAPI 5 có hầu hết các giọng nói bạn đã mua hoặc tự cài đặt, bao gồm cả các giọng 32-bit cũ. Nếu bạn có cùng một giọng nói ở cả 32-bit và 64-bit, bạn có thể ẩn giọng 32-bit.
* SAPI 4 có các bộ tổng hợp giọng nói rất cũ, chẳng hạn như Microsoft Sam. Mục này chỉ được liệt kê nếu bạn đã cài đặt nó.

Để gán cho một cuốn sách giọng nói riêng, hãy mở Cài đặt khi bạn đang ở trong cuốn sách đó, chọn giọng nói, rồi chọn "Use this voice, rate and pitch for this book only".

### Từ điển phát âm

Nếu một giọng nói cứ đọc sai một từ, bạn có thể sửa bằng Từ điển phát âm, trên tab Âm thanh của Cài đặt. Chọn Thêm, nhập từ vào ô Mẫu, rồi nhập cách từ đó nên được đọc vào ô Thay thế. Chữ hoa phải khớp. Nếu bạn để trống phần thay thế, từ đó sẽ bị bỏ qua.

Một quy tắc có thể áp dụng cho tất cả giọng nói hoặc chỉ một số giọng nói. Khi đã chọn "Chỉ khớp toàn bộ từ", một quy tắc cho "Ann" sẽ không ảnh hưởng đến "Annual".

Biểu thức chính quy cũng dùng được. Đặt "Áp dụng cho" thành "Toàn bộ đoạn văn", rồi chọn "Biểu thức chính quy". Trong phần thay thế, `\1` là nội dung mà nhóm đầu tiên khớp được.

### Sách nói

Paperback phát các tệp M4B, MP3, FLAC, Ogg, Opus, WAV và AIFF, sách DAISY, cùng các tệp zip chứa tệp MP3 hoặc M4B. Ứng dụng ghi nhớ chính xác thời điểm bạn dừng lại.

* `'` và `;` tua tới và tua lùi 10 giây. `Shift+'` và `Shift+;` thay đổi mức này thành bất kỳ giá trị nào từ 5 giây đến một giờ.
* `Ctrl+Shift+.` và `Ctrl+Shift+,` thay đổi tốc độ, từ 0.5x đến 4x. Tốc độ này giống nhau cho tất cả sách nói của bạn.
* `Ctrl+'` và `Ctrl+;` thay đổi âm lượng, từ 10% đến 200%. Mỗi cuốn sách có âm lượng riêng.
* `Ctrl+J` chuyển đến một thời điểm, chẳng hạn `1:23:45`. Bạn cũng có thể nhập `+5:00` để nhảy tới trước năm phút, hoặc `-5:00` để quay lại. Tính năng này không hoạt động trong một số sách DAISY, vì các sách đó không cho biết độ dài của bản ghi âm.
* `=` cho bạn biết bạn đã nghe đến đâu trong sách, và `Shift+=` cho biết bạn đã nghe đến đâu trong chương.

Một số sách DAISY có cả toàn văn lẫn bản ghi âm. Trong các sách đó, con trỏ đi theo phần tường thuật âm thanh, và khi nhảy đến một tiêu đề thì bản ghi âm cũng chuyển đến đó. Bạn có thể tắt tính năng này bằng tùy chọn "Sync caret to audio playback" trên tab Âm thanh của Cài đặt.

Nếu việc tua dừng lại ở cuối chương, hãy bật "Seeking past the end of a chapter continues into the next" trên cùng tab đó.

### Hẹn giờ tắt

`Ctrl+Shift+S` đặt hẹn giờ tắt. Khi hết thời gian, Paperback sẽ lưu vị trí của bạn và đóng. Nhấn `Ctrl+Shift+S` lần nữa để hủy. Thanh trạng thái hiển thị thời gian còn lại.

## Quét và OCR

OCR chuyển hình ảnh chứa văn bản thành văn bản mà bạn có thể đọc. Paperback dùng tính năng OCR tích hợp sẵn trong Windows và macOS, tính năng này đọc các ngôn ngữ bạn đã thêm trong cài đặt hệ thống. Trên Linux, hãy cài đặt Tesseract và các gói ngôn ngữ của nó từ trình quản lý gói.

### PDF được quét

Một số tệp PDF chỉ là hình ảnh của các trang. Paperback hiển thị "[Image only. Press enter to OCR.]" trên từng trang như vậy, và nhấn `Enter` tại đó sẽ đọc trang đó.

Để đọc tất cả, hãy nhấn `Ctrl+Shift+O` để mở Batch OCR và chọn OCR. Bạn có thể nhập một phạm vi trang thay thế. Batch OCR bỏ qua các trang đã có văn bản, trừ khi bạn chọn "Include text pages too". Để dừng, hãy nhấn lại `Ctrl+Shift+O`.

Một số tệp PDF có văn bản vô nghĩa, thường do người khác thực hiện OCR kém. `Ctrl+Shift+R` đọc lại trang bạn đang xem và thay thế nội dung trước đó. Phím tắt này cũng hoạt động trong truyện tranh.

Paperback lưu văn bản mà nó nhận dạng được, và văn bản đó vẫn còn khi bạn mở lại tài liệu lần sau.

### Văn bản trong hình ảnh

Nhấn `Enter` trên một hình ảnh để đọc văn bản trong đó. Nếu hình ảnh cũng là một liên kết, `Enter` sẽ mở liên kết, và menu ngữ cảnh (`Shift+F10`) có lệnh để đọc hình ảnh. Cũng trong menu này, bạn có thể lưu hình ảnh vào một tệp.

### Quét giấy

Tệp > Quét tài liệu quét giấy bằng máy quét của bạn và mở bản quét dưới dạng tài liệu. Paperback đọc to từng bước, và cửa sổ riêng của máy quét không bao giờ mở ra.

Bất kỳ máy quét nào hoạt động trong ứng dụng quét riêng của hệ thống bạn đều có thể hoạt động ở đây, kể cả máy quét qua mạng. Trên Linux, hãy cài đặt `sane-utils`, và `sane-airscan` cho máy quét qua mạng.

Lần đầu tiên, Paperback tìm các máy quét và liệt kê chúng. Sau đó, Paperback dùng máy quét mà bạn đã dùng lần trước. Tìm máy quét khác sẽ tìm lại. Bạn có thể chọn:

* Nguồn: mặt kính phẳng, hoặc một hoặc cả hai mặt của mỗi tờ trong khay nạp tài liệu.
* Màu: thang độ xám hoặc màu. OCR đọc cả hai tốt như nhau, và tệp thang độ xám có kích thước chỉ bằng một phần ba.
* Độ phân giải: 300 DPI là tốt nhất cho OCR.
* Bỏ qua trang trống: dùng cho khay nạp tài liệu, và mặc định là tắt. Một trang chỉ có chữ ký mờ trên đó có thể trông như trang trống.

Paperback ghi nhớ các lựa chọn này cho từng máy quét.

### Sử dụng máy quét mặt kính

Đặt một trang úp mặt xuống mặt kính và chọn Quét. Paperback đọc trang đó, mở bản quét dưới dạng tài liệu và cho bạn biết kết quả, chẳng hạn như "Page 1: 245 words." Sau đó tiêu điểm nằm ở Quét trang tiếp theo, bên dưới văn bản. Đặt trang tiếp theo xuống rồi nhấn `Enter`, hoặc nhấn `Shift+Tab` để đọc những gì bạn đã quét được cho đến lúc này.

Nếu một trang trông như trống, có thể nó bị đặt ngược mặt. Hãy lật trang lại rồi chọn Quét lại, hoặc chọn Bỏ qua để không đưa trang đó vào. Nếu một trang có rất ít văn bản, hoặc văn bản bị tràn ra ngoài mép, có thể trang đó bị đặt lệch, và Paperback cũng đề xuất Quét lại cho trường hợp này.

### Sử dụng khay nạp tài liệu

Nạp các trang của bạn và chọn Quét. Tài liệu sẽ mở sau khi trang đầu tiên được đọc xong, và bạn có thể bắt đầu đọc trong khi các trang còn lại đang được quét. Các trang mới được thêm vào cuối và không làm bạn bị chuyển vị trí. Khi khay nạp hết giấy, Paperback sẽ thông báo đã quét bao nhiêu trang và những trang nào có sự cố. Để thêm trang, hãy nạp chúng, nhấn `Tab` để đến Quét thêm bên dưới văn bản, rồi nhấn `Enter`. Dừng nằm ở cùng vị trí đó trong khi các trang đang được quét.

Các trang bị lộn ngược hoặc nằm ngang sẽ được xoay lại đúng chiều, dù quét từ mặt kính phẳng hay từ khay nạp.

Khi bật "Bỏ qua trang trống", trang có mực in luôn được giữ lại, ngay cả khi OCR không đọc được. Ảnh chụp và chữ viết tay vẫn được giữ. Khi không bật tùy chọn này, các trang trống sẽ được giữ lại, và Paperback cho bạn biết đó là những trang nào.

Bạn không thể lưu hoặc đóng bản quét cho đến khi trang cuối cùng được đọc xong.

### Thêm trang sau

Bất kỳ tài liệu nào bạn đã quét bằng Paperback đều có nút Quét thêm bên dưới văn bản, kể cả tài liệu bạn đã lưu và mở lại. Bằng cách này, bạn có thể giữ cả một chồng thư trong một tài liệu. Các trang được thêm vào một bản quét đã lưu sẽ được lưu ngay khi được quét.

Tệp > Quét thêm trang thực hiện điều tương tự từ bất kỳ vị trí nào trong tài liệu. Lệnh này không có phím tắt cho đến khi bạn gán một phím bằng Tùy chỉnh phím tắt, trên tab Chung của Cài đặt.

### Lưu bản quét

Tệp > Lưu bản quét thành, hoặc Lưu bên dưới văn bản, lưu một kho lưu trữ truyện tranh (`.cbz`) gồm các trang, kèm theo văn bản bên trong. Paperback mở tệp này trên bất kỳ máy tính nào mà không cần chạy OCR lại, và các trình đọc truyện tranh khác sẽ hiển thị các trang.

Bạn cũng có thể lưu một tệp PDF, hoặc một tệp JPEG cho từng trang, để in hoặc gửi cho người khác. Các tệp này chỉ có hình ảnh mà không có văn bản, nên Paperback vẫn coi bản quét là chưa được lưu. Nếu chỉ cần văn bản, hãy dùng Tệp > Xuất.

Paperback sẽ hỏi trước khi đóng một bản quét mà bạn chưa lưu. Nếu bạn thoát khi đang mở một bản quét, hoặc Paperback bị treo, bản quét vẫn còn đó vào lần tiếp theo bạn khởi động ứng dụng.

## Sách Braille

Paperback mở các tệp BRF, PEF, eBraille và BES, cùng sách Braille từ BARD, rồi chuyển chúng trở lại thành chữ in. Chúng hoạt động với giọng đọc, Tìm và mọi tính năng khác, giống như bất kỳ cuốn sách nào.

Các tệp BRF tiếng Anh không cho biết chúng dùng EBAE hay UEB, nên Paperback tự suy ra từ văn bản. Nếu Paperback nhận sai, hãy chọn mã đúng từ Xem > Mã Braille. Với các ngôn ngữ khác, hãy chọn mã trong mục "Mã Braille của sách BRF và PEF" trên tab Tài liệu của Cài đặt. Sách eBraille và BARD cho biết chúng dùng mã nào.

Sách tiếng Nhật được chuyển về dạng kana, vì Braille không ghi lại chữ kanji.

Nếu bạn đọc bằng màn hình Braille, hãy bật "Giữ sách Braille ở dạng Braille, để đọc trên màn hình Braille" trên tab Tài liệu. Khi đó bạn sẽ nhận được Braille đúng như khi nó được viết.

## Thay đổi giao diện hiển thị của sách

Tất cả các mục này nằm trên tab Giao diện của Cài đặt:

* Phông chữ, cùng với cỡ chữ và màu sắc. Chọn phông chữ sẽ mở cửa sổ phông chữ của hệ thống.
* Màu nền. Dùng màu giấy cho bạn màu trắng ngà ấm, hoặc màu đen ấm gần như đen nếu văn bản của bạn có màu sáng.
* Tự động ngắt dòng, mà bạn cũng có thể bật/tắt bằng `Ctrl+Alt+W`.
* Giới hạn độ dài dòng giữ các dòng ở khoảng số ký tự bạn chọn, từ 20 đến 200. Tùy chọn này cần bật tự động ngắt dòng. Trình đọc màn hình của bạn cũng đọc các dòng ngắn hơn.
* Khoảng cách dòng, đoạn văn và ký tự.
* Căn lề văn bản.

`F11` (`Control+Cmd+F` trên macOS) là chế độ toàn màn hình.

## Thay đổi cách đọc tài liệu

### PDF đọc sai thứ tự

Tệp PDF có thể lưu văn bản theo bất kỳ thứ tự nào, và có tệp đặt cột thứ hai vào giữa cột thứ nhất. Hãy mở `Xem > Bố cục trang` và thử các tùy chọn sau:

* Tự động làm theo thứ tự mà tệp PDF cung cấp và nối các dòng thành đoạn văn. Đây là mặc định.
* Theo cột bỏ qua thứ tự đó và xác định các cột dựa trên vị trí của văn bản trên trang.
* Theo cột, từng dòng riêng biệt làm tương tự, nhưng không nối các dòng. Tùy chọn này phù hợp với thơ và mã nguồn.
* Từng dòng riêng biệt, theo thứ tự của tài liệu làm theo thứ tự của tệp PDF mà không nối các dòng.

Paperback ghi nhớ lựa chọn của bạn cho tài liệu đó. Để thay đổi cho tất cả tài liệu, hãy dùng tab Tài liệu trong Cài đặt. Tệp XPS hoạt động theo cách tương tự.

Paperback cũng loại bỏ đầu trang và chân trang lặp lại trên mỗi trang. Nếu việc đó xóa mất nội dung bạn muốn giữ, hãy tắt "Xóa đầu trang và chân trang lặp lại" trên tab Tài liệu.

### Tệp văn bản đầy ký tự sai

Một tệp văn bản cũ có thể không cho biết nó dùng bảng mã ký tự nào, và đôi khi Paperback đoán sai. Hãy chọn bảng mã đúng từ Xem > Mở lại với bảng mã, và Paperback sẽ ghi nhớ lựa chọn đó cho tệp này. Cách này áp dụng cho văn bản thuần túy, HTML, Markdown và reStructuredText.

### Dòng trống trong tệp văn bản

Khi tệp TXT hoặc RTF có nhiều dòng trống liên tiếp, Paperback chỉ hiển thị một dòng. Để loại bỏ hoàn toàn các dòng trống, hãy bật "Remove blank lines from TXT and RTF documents" trên tab Tài liệu. Hãy để tùy chọn này tắt đối với những cuốn sách có dòng bị ngắt theo độ rộng cố định, chẳng hạn như sách của Project Gutenberg, nơi một dòng trống là dấu hiệu kết thúc đoạn văn.

### Toán học

"Hiển thị toán học dưới dạng" trên tab Tài liệu của Cài đặt chọn cách viết công thức trong văn bản: AsciiMath (`x^2 + 1/2`), từ ngữ thuần túy, Braille Nemeth hoặc Unified English Braille. Chức năng Đọc to luôn đọc chúng bằng lời. Nhấn `Enter` trên một công thức sẽ mở công thức đó cho các lệnh toán học riêng của trình đọc màn hình của bạn.

Paperback đọc văn bản nằm giữa các dấu đô la trong Markdown là toán học. Nếu tệp của bạn dùng dấu đô la cho giá tiền, hãy tắt tùy chọn đó trên cùng tab này.

### Liên kết, hình ảnh và bảng

Những tùy chọn này cũng nằm trên tab Tài liệu:

* "Mark links in the text" là tùy chọn giúp trình đọc màn hình của bạn đọc "liên kết". Tùy chọn này được bật sẵn trên Windows và macOS.
* "Hide images and figures" loại bỏ hình ảnh và phần mô tả của chúng khỏi văn bản. Các trang được quét và truyện tranh vẫn giữ phần mô tả của chúng.
* "Render tables inline" đưa văn bản của bảng vào tài liệu. Hãy tắt tùy chọn này để thay vào đó có một liên kết đến từng bảng.

### Sách có nhiều hơn một phiên bản

Một số sách EPUB chứa nhiều hơn một phiên bản của cùng một văn bản, chẳng hạn bản gốc và bản dịch. `F8` chuyển đến phiên bản tiếp theo, và `Shift+F8` chuyển đến phiên bản trước. Bạn vẫn ở đúng đoạn đang đọc, và Paperback sẽ thông báo đó là phiên bản nào.

`Ctrl+F8` (`Cmd+F8` trên macOS) liệt kê các phiên bản. Bỏ chọn một phiên bản ở đó, và `F8` sẽ bỏ qua phiên bản đó trong cuốn sách này.

Paperback mở sách ở phiên bản được đánh dấu cho ngôn ngữ của bạn, hoặc nếu không có thì mở phiên bản đầu tiên. Sau khi bạn đã chọn một phiên bản, Paperback sẽ mở sách ở phiên bản đó.

### Các tệp thay đổi và các tệp từ web

Nếu một tệp thay đổi khi bạn đang mở nó, Paperback sẽ đọc lại tệp và giữ nguyên vị trí của bạn. Bạn có thể tắt tính năng này trên tab Chung của Cài đặt, và nhấn `F5` để tự đọc lại.

`Ctrl+L` (`Cmd+Option+O` trên macOS) mở một tài liệu từ một liên kết web. `F5` tải lại tài liệu đó. Khi Paperback khởi động, ứng dụng sẽ tải lại các tài liệu mà bạn đã mở nếu chúng có dung lượng từ 2 MB trở xuống.

### Tài liệu gốc

`Ctrl+Shift+V` mở nội dung bạn đang đọc trong Web View, một cửa sổ trình duyệt nhỏ. `Escape` đóng cửa sổ đó. `Ctrl+U` mở mã nguồn của tài liệu trong một tab mới.

## Xuất

`Ctrl+E` xuất tài liệu dưới dạng văn bản thuần túy. Tệp > Xuất cũng có HTML và Markdown, giữ nguyên tiêu đề, liên kết và danh sách. Công cụ > Xuất vùng chọn chỉ xuất phần văn bản bạn đã chọn, ở bất kỳ định dạng nào trong ba định dạng này.

Để chuyển đổi nhiều tệp cùng lúc, hãy dùng [pb](#pb-the-command-line-tool).

## Scribe for Documents

Scribe for Documents là dịch vụ trực tuyến của Pneuma Solutions giúp làm cho tài liệu trở nên dễ truy cập. Dịch vụ này đọc các trang được quét và mô tả hình ảnh. Bạn cần có một tài khoản, và mỗi trang bạn chuyển đổi sẽ dùng một trong các trang Scribe của bạn. Paperback hoạt động cùng dịch vụ này trên Windows và macOS.

### Đang đăng nhập

Chọn Đăng nhập trên tab Scribe của Cài đặt, đăng nhập bằng trình duyệt của bạn, rồi quay lại Paperback. Sau đó tab này sẽ hiển thị số trang bạn còn lại, cùng các cài đặt tài khoản của bạn cho những lần chuyển đổi mới, chẳng hạn như ngôn ngữ, giọng nói và bảng Braille. Các cài đặt này được chia sẻ với trang web Scribe.

### Chuyển đổi tài liệu

Dịch vụ > Scribe > Chuyển đổi tài liệu sẽ chuyển đổi tài liệu đang mở, hoặc một tài liệu khác mà bạn chọn. Paperback cho bạn biết nó sẽ dùng bao nhiêu trang trước khi bắt đầu. Nếu bạn không có đủ, Scribe sẽ chuyển đổi bản xem trước miễn phí của vài trang đầu tiên.

Bạn có thể bắt đầu đọc trong khi phần còn lại đang được chuyển đổi. Đối với tệp PDF, thanh trạng thái hiển thị mức độ hoàn thành.

### Tài liệu Scribe của bạn

Dịch vụ > Scribe > Tài liệu của tôi liệt kê mọi thứ trong tài khoản của bạn. Bạn có thể mở một tài liệu, chuyển vào Thùng rác, hoặc lưu dưới dạng EPUB, Word, PDF, HTML, Braille, DAISY, MP3 hoặc MOBI. Việc tạo tệp có thể mất một lúc. Nếu bạn hủy, Scribe vẫn tiếp tục xử lý, và khi chọn Lưu thành lần nữa, quá trình sẽ được tiếp tục từ đó.

Một bản chuyển đổi vẫn nằm trong tài khoản Scribe của bạn, và Paperback không giữ bản sao. Lưu thành tệp nếu bạn muốn giữ vị trí đọc và dấu trang trong đó. Scribe xóa vĩnh viễn các tài liệu trong Thùng rác sau 7 ngày.

## iPhone, iPad và Android

Paperback có trên App Store dành cho iPhone và iPad (iOS 17 trở lên) và trên Google Play dành cho Android (7 trở lên). Ứng dụng mở được các định dạng giống như trên máy tính.

### Mở sách

Nhấn Mở sách, hoặc mở một tệp từ ứng dụng khác và chọn Paperback. Nếu bạn chưa có sẵn cuốn sách nào, Try a Sample Book sẽ mở bản có hình minh họa của *Alice's Adventures in Wonderland*.

Nhấn và giữ Mở sách, hoặc dùng các hành động của trình đọc màn hình của nút này, để nhập và xuất tệp `.paperback`. Tài liệu gần đây cũng nằm ở đó trên iOS, còn Android có một lệnh để mở liên kết web.

Android cũng có trình duyệt tệp riêng, bạn có thể bật trong Cài đặt. Trình duyệt này cần quyền Truy cập tất cả tệp và mở các tệp lớn mà không cần sao chép trước.

### Nghe và đọc

Công tắc bên dưới các tab có hai lựa chọn. Trong Đọc, bạn đọc văn bản bằng trình đọc màn hình hoặc bằng mắt. Trong Nghe, Paperback đọc cho bạn nghe, và tiếp tục chạy ở chế độ nền cũng như khi khóa màn hình. Sách nói phát bản ghi âm riêng của chúng trong Nghe.

Nghe hiển thị chương bạn đang đọc và thanh trượt Tiến độ đọc sách, di chuyển trong sách từng phần trăm một. Trên Android, Hiển thị tiến độ chương sẽ thêm mức bạn đã đọc được trong chương.

### Thanh đọc

Thanh ở cuối màn hình có:

* Đơn vị để di chuyển, chẳng hạn như đoạn văn, tiêu đề hoặc trang. Vuốt lên hoặc xuống trên thanh này để thay đổi.
* Trước, phát và tiếp theo.
* Tốc độ đọc. Vuốt lên hoặc xuống để thay đổi.

Bạn cũng có thể vuốt lên hoặc xuống trên nút phát để di chuyển. Nếu bạn thường xuyên làm như vậy, hãy bật "Hide previous and next buttons" trong Cài đặt. "Swipe up moves forward" thay đổi hướng của các thao tác vuốt.

### Dấu trang và ghi chú

Nút dấu trang ở phía trên sẽ đặt dấu trang cho đoạn văn của bạn, hoặc xóa dấu trang mà đoạn văn đó đang có. Trong sách nói không có văn bản, nút này giữ lại thời điểm chính xác. Nhấn và giữ nút này, hoặc dùng các hành động của trình đọc màn hình, để viết ghi chú hoặc mở danh sách dấu trang.

Trong Đọc, mỗi đoạn văn đều có các hành động của trình đọc màn hình cho dấu trang và ghi chú của nó. Trên iOS, rotor của VoiceOver cũng có Dấu trang. Trong Nghe, ghi chú của một đoạn văn được hiển thị bên dưới đoạn văn đó, và bạn nhấn vào ghi chú để chỉnh sửa.

Vuốt trên một dấu trang trong danh sách trên iOS, hoặc nhấn và giữ dấu trang đó trên Android, để chỉnh sửa ghi chú hoặc xóa dấu trang. Các hành động của trình đọc màn hình cũng làm được như vậy.

Khi một cuốn sách đã có dấu trang, bạn có thể di chuyển qua các dấu trang đó trên thanh đọc.

### Các phiên bản của một cuốn sách

Bạn có thể chuyển đổi giữa các phiên bản của một cuốn sách có nhiều hơn một phiên bản. Bạn vẫn ở đúng đoạn mà bạn đang đọc.

* Để chọn từ danh sách, hãy chọn Phiên bản trong Thêm tùy chọn. Nhấn Chỉnh sửa tại đó để tắt một phiên bản. Khi đó các thao tác lướt và vuốt sẽ bỏ qua phiên bản này trong cuốn sách này, nhưng bạn vẫn có thể chọn nó từ danh sách.
* Trong Nghe, phiên bản nằm ngay phía trên thanh trượt Tiến độ đọc sách. Vuốt lên hoặc xuống trên phiên bản để thay đổi, hoặc nhấn đúp vào đó để mở danh sách.
* Trong Đọc trên iOS, lướt sang trái bằng ba ngón tay để chuyển đến phiên bản tiếp theo, và sang phải để chuyển đến phiên bản trước. VoiceOver cho biết đó là phiên bản nào.

### Thêm tùy chọn

Menu này có mọi thứ còn lại:

* Mục lục mở ở chương bạn đang đọc.
* Phiên bản liệt kê các phiên bản của một cuốn sách có nhiều hơn một phiên bản.
* Thành phần liệt kê các tiêu đề hoặc liên kết của tài liệu.
* Tìm hoạt động giống như trên máy tính. Sau khi tìm kiếm trong Nghe, bạn cũng có thể di chuyển theo các kết quả khớp trên thanh đọc. Paperback sẽ dừng sau khi đọc một kết quả khớp, trừ khi bạn tắt "Stop reading after search matches" trong Cài đặt.
* Chuyển đến nhảy đến một dòng, trang hoặc phần trăm.
* Tài liệu gần đây liệt kê mọi thứ bạn đã mở. Nếu bạn đã di chuyển một tệp, hãy dùng Định vị để tìm lại tệp đó.
* Thông tin tài liệu có tiêu đề, tác giả, tiến độ đọc của bạn và số từ.
* Xuất lưu tài liệu dưới dạng văn bản thuần túy, HTML hoặc Markdown.
* Hẹn giờ tắt dừng đọc sau khoảng thời gian bạn chọn. Mở lại để xem còn bao nhiêu thời gian, hoặc để hủy hẹn giờ.
* Speech for This Book, trên iOS, cho cuốn sách này giọng nói, tốc độ hoặc cao độ riêng.
* Reopen with Encoding, trên Android, sửa các tệp văn bản bị sai chữ.

Để đóng mọi tài liệu trên iOS, hãy nhấn và giữ bất kỳ tab nào. Trên Android, Đóng tất cả nằm trong menu này.

### Cài đặt trên điện thoại

Giọng nói, tốc độ đọc, cao độ, khoảng dừng giữa các đoạn văn và từ điển phát âm nằm trong phần chuyển văn bản thành lời nói. Android cũng cho phép chọn công cụ đọc tại đó.

Khả năng đọc gồm cỡ chữ, khoảng cách, căn lề, phông chữ có chân, văn bản tương phản cao và Trang giấy, một nền màu ấm được bật sẵn theo mặc định. iOS cũng có thể được đặt sang chế độ sáng hoặc tối.

Bạn cũng có thể thay đổi bố cục trang của tệp PDF, cách viết công thức toán và việc có ẩn hình ảnh hay không. Các tùy chọn này hoạt động giống như [trên máy tính](#changing-how-documents-are-read).

### Bàn phím và tai nghe

Nếu bạn kết nối bàn phím, các phím chữ để di chuyển và phím tắt cho dấu trang, Tìm, Chuyển đến, mục lục và hẹn giờ tắt đều giống như trên máy tính. Dùng `Cmd` thay cho `Ctrl` trên iOS. `Space` để phát và tạm dừng. `F8` và `Shift+F8` chuyển đến phiên bản tiếp theo và phiên bản trước của một cuốn sách, và trên Android `Ctrl+F8` liệt kê các phiên bản. Trên iOS, các phím chữ chỉ hoạt động khi tính năng Quick Nav bằng một chữ cái của VoiceOver được tắt.

Trên Android, nhấn nút trên tai nghe của bạn một lần để phát hoặc tạm dừng, hai lần để tiến tới và ba lần để quay lại.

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

## Phím tắt

Bạn có thể thay đổi tất cả các phím tắt này bằng Tùy chỉnh phím tắt, trên tab Chung của Cài đặt. Trên máy Mac, hãy dùng `Cmd` thay cho `Ctrl`, trừ khi có phím khác được nêu.

Dấu câu được gọi tên theo các phím trên bàn phím US. Với bố cục bàn phím khác, hãy nhấn phím ở cùng vị trí. Ví dụ, trên bàn phím Hungary, phím có nhãn `é` hoạt động như `;`.

Có một phím tắt hoạt động từ bất kỳ chương trình nào trên Windows và Linux: `Ctrl+Alt+P` hiển thị hoặc ẩn Paperback. Bạn có thể thay đổi phím tắt này trên tab Toàn hệ thống của Tùy chỉnh phím tắt.

### Tệp

* `Ctrl+O`: Mở một tài liệu.
* `Ctrl+L` (`Cmd+Option+O` trên macOS): Mở một tài liệu từ liên kết web.
* `Ctrl+F4` (`Cmd+W` trên macOS): Đóng tài liệu.
* `Ctrl+Shift+F4` (`Cmd+Shift+W` trên macOS): Đóng tất cả tài liệu.
* `Ctrl+Shift+T`: Mở lại tài liệu bạn vừa đóng.
* `Ctrl+R`: Liệt kê mọi tài liệu bạn đã mở.
* `Ctrl+Shift+C`: Hiển thị tệp trong thư mục của nó.
* `Ctrl+E`: Xuất sang văn bản thuần túy.
* `Ctrl+Shift+E`: Xuất dấu trang, ghi chú và vị trí đọc sang tệp `.paperback`.
* `Ctrl+Shift+I`: Nhập một tệp `.paperback`.
* `Ctrl+Alt+E`: Xuất dấu trang và ghi chú dưới dạng văn bản hoặc HTML.
* `Ctrl+Q`: Thoát.

Quét tài liệu, Lưu bản quét thành, cũng như xuất sang HTML và Markdown sẽ không có phím tắt cho đến khi bạn gán phím tắt cho chúng.

### Chỉnh sửa

* `Ctrl+F`: Tìm.
* `F3` (`Cmd+G` trên macOS): Tìm tiếp theo.
* `Shift+F3` (`Cmd+Shift+G` trên macOS): Tìm trước.
* `F6`: Chọn thêm: từ, câu, dòng, đoạn văn, trang, rồi đến toàn bộ tài liệu. macOS và Linux bỏ qua dòng.
* `Shift+F6`: Chọn ít hơn.
* `Ctrl+F6`: Đọc phần đang chọn.
* `Alt+F9` (`Cmd+F9` trên macOS): Đánh dấu đầu vùng chọn.
* `Alt+F10` (`Cmd+F10` trên macOS): Sao chép từ điểm đánh dấu đến con trỏ.
* `Alt+Shift+F9` (`Cmd+Shift+F9` trên macOS): Nhảy về điểm đánh dấu.

### Xem

* `F5`: Tải lại tài liệu.
* `F8` / `Shift+F8`: Phiên bản tiếp theo hoặc trước của một cuốn sách có nhiều hơn một phiên bản.
* `Ctrl+F8` (`Cmd+F8` trên macOS): Liệt kê các phiên bản của cuốn sách.
* `Ctrl+Alt+W`: Bật hoặc tắt tự động ngắt dòng.
* `F11` (`Control+Cmd+F` trên macOS): Toàn màn hình.
* `Ctrl+Shift+V`: Mở trong web view.
* `Ctrl+U`: Xem mã nguồn.

### Đi

Thêm `Shift` vào các phím chữ cái và số để chuyển đến mục trước đó.

* `Ctrl+T`: Mục lục.
* `F7`: Danh sách phần tử.
* `Ctrl+G` (`Cmd+L` trên macOS): Chuyển đến một dòng.
* `Ctrl+Shift+G` (`Cmd+Shift+L` trên macOS): Chuyển đến một tỷ lệ phần trăm.
* `Ctrl+P`: Chuyển đến một trang.
* `=`: Thông báo bạn đã đọc đến đâu trong tài liệu, cùng với trang hoặc thời gian.
* `Alt+Left` (`Cmd+[` trên macOS): Quay lại.
* `Alt+Right` (`Cmd+]` trên macOS): Tiến tới.
* `[` và `]`: Phần trước và phần tiếp theo.
* `H`: Tiêu đề tiếp theo.
* `1` đến `6`: Tiêu đề tiếp theo ở cấp đó.
* `P`: Trang tiếp theo.
* `K`: Liên kết tiếp theo.
* `L`: Danh sách tiếp theo.
* `I`: Mục danh sách tiếp theo.
* `T`: Bảng tiếp theo.
* `G`: Hình ảnh tiếp theo.
* `F`: Hình minh họa tiếp theo.
* `M`: Công thức tiếp theo.
* `S`: Dấu phân cách tiếp theo.
* `,`: Vượt qua phần cuối của danh sách hoặc bảng. `Shift+,` chuyển đến phần đầu của danh sách hoặc bảng đó.

### Dấu trang

* `Ctrl+Shift+B`: Thêm hoặc xóa một dấu trang.
* `Ctrl+Shift+N`: Thêm hoặc chỉnh sửa một ghi chú.
* `Ctrl+Shift+W` (`Control+Shift+W` trên macOS): Đọc ghi chú trong cửa sổ riêng.
* `B` và `Shift+B`: Dấu trang tiếp theo và dấu trang trước.
* `N` và `Shift+N`: Ghi chú tiếp theo và ghi chú trước.
* `Ctrl+B`: Liệt kê dấu trang và ghi chú.
* `Ctrl+Alt+B`: Chỉ liệt kê dấu trang.
* `Ctrl+Alt+M`: Chỉ liệt kê ghi chú.
* `/`: Đặt dấu trang tạm thời của bạn.
* `\`: Chuyển đến dấu trang tạm thời của bạn.

### Âm thanh

* `Ctrl+Space` (`Control+Space` trên macOS): Phát hoặc tạm dừng.
* `'` và `;`: Tua tới và tua lùi.
* `Shift+'` và `Shift+;`: Tua nhiều hơn hoặc ít hơn mỗi lần.
* `Ctrl+Shift+.` và `Ctrl+Shift+,`: Nhanh hơn và chậm hơn.
* `Ctrl+'` và `Ctrl+;`: To hơn và nhỏ hơn.
* `Ctrl+J`: Chuyển đến một thời điểm trong sách nói.
* `Shift+=`: Thông báo bạn đã nghe được bao nhiêu của chương và còn lại bao nhiêu.

### Công cụ và Trợ giúp

* `Ctrl+W` (`Control+W` trên macOS): Số từ và thời gian đọc, cho vùng chọn nếu có.
* `Ctrl+I`: Thông tin tài liệu.
* `Ctrl+Shift+O`: Batch OCR.
* `Ctrl+Shift+R`: Nhận dạng trang hiện tại bằng OCR.
* `Ctrl+Shift+S`: Đặt hoặc hủy hẹn giờ tắt.
* `Ctrl+,`: Cài đặt.
* `F1`: Mở hướng dẫn này trong trình duyệt của bạn.
* `Shift+F1`: Mở hướng dẫn này trong Paperback.
* `Ctrl+Shift+U`: Kiểm tra cập nhật.
* `Ctrl+D`: Quyên góp.
* `Ctrl+F1`: Giới thiệu về Paperback.

### Tab và tài liệu

* `Ctrl+Tab` và `Ctrl+Shift+Tab`: Tài liệu tiếp theo và tài liệu trước.
* `Ctrl+1` đến `Ctrl+9`: Chuyển đến một trong chín tài liệu đầu tiên.
* `Delete`, trên hàng tab: Đóng tài liệu đó.
* `Enter` hoặc `Space`: Theo liên kết, hoặc mở bảng hay công thức.
* `Enter` trên trang được quét hoặc hình ảnh: Đọc văn bản của nó bằng OCR.
* `Shift+F10`: Mở menu ngữ cảnh.

## Cài đặt

Nhấn `Ctrl+,` để mở Cài đặt. Trên macOS, các thay đổi được áp dụng ngay khi bạn thực hiện. Ở các hệ điều hành khác, các thay đổi được áp dụng khi bạn nhấn OK.

### Chung

* "Khôi phục tài liệu đã mở trước đó khi khởi động" được bật ngay từ đầu.
* "Tự động tải lại tài liệu đã thay đổi" được bật ngay từ đầu.
* "Số lượng tài liệu gần đây cần hiển thị" là số tài liệu có trong menu Tài liệu gần đây. Hiển thị tất cả, trong menu đó, luôn hiển thị toàn bộ tài liệu.
* "Khởi động ở chế độ toàn màn hình" mở cửa sổ của Paperback ở kích thước tối đa.
* "Thu nhỏ xuống khay hệ thống" dành cho Windows.
* "Kiểm tra cập nhật khi khởi động", và thời gian chờ trước khi hỏi lại nếu bạn chọn không.
* "Ngôn ngữ" là ngôn ngữ mà chính Paperback sử dụng.
* Tùy chỉnh phím tắt.

### Đọc

* "Hiển thị menu Đi gọn" đặt các lệnh dành cho tiêu đề, liên kết, v.v. vào các menu con. Hãy tắt tùy chọn này để hiển thị tất cả trong một menu dài.
* "Điều hướng xoay vòng" bắt đầu lại từ đầu kia khi không còn tiêu đề, liên kết, v.v. nào nữa.
* "Di chuyển đến đầu dòng" đặt con trỏ ở đầu mỗi dòng mà bạn di chuyển đến bằng phím mũi tên. Tùy chọn này dành cho Windows.
* "Đánh dấu văn bản tìm thấy" chọn nội dung mà Tìm đã tìm thấy.
* "Mở rộng vùng chọn từ vị trí con trỏ ban đầu" làm cho mỗi lần nhấn `F6` bắt đầu từ vị trí con trỏ đã ở, chứ không phải từ phần đã được chọn.
* "Tốc độ đọc (số từ mỗi phút)" dùng để tính thời gian đọc trong Số từ.

### Âm thanh

Chương [Nghe](#listening) trình bày về các giọng nói và từ điển phát âm.

* "Âm thanh dấu trang và ghi chú" chọn thời điểm phát các âm thanh đó.
* "Đồng bộ con trỏ với phần phát âm thanh" di chuyển con trỏ cùng với phần tường thuật âm thanh.
* "Mức tua âm thanh" là khoảng cách mà `'` và `;` tua trong sách nói.
* "Tua qua cuối chương sẽ tiếp tục sang chương tiếp theo".

### Giao diện và Tài liệu

Xem [Thay đổi giao diện của sách](#changing-how-books-look), [Thay đổi cách đọc tài liệu](#changing-how-documents-are-read) và [Sách Braille](#braille-books).

### Scribe

Xem [Scribe for Documents](#scribe-for-documents). Tab này có trên Windows và macOS.

### Nâng cao

* "Kênh cập nhật" có thể là Ổn định hoặc Dev. Dev cung cấp cho bạn mọi thay đổi ngay khi tôi thực hiện, kể cả lỗi.
* "Mức ghi nhật ký" là mức độ Paperback ghi vào nhật ký của nó. Hãy để ở Gỡ lỗi, vì điều đó giúp tôi sửa sự cố mà bạn báo cáo.

## pb, công cụ dòng lệnh

`pb` chuyển đổi mọi tài liệu mà Paperback có thể mở sang văn bản thuần túy, HTML hoặc Markdown. Công cụ này đi kèm với Paperback. Trên Windows, trình cài đặt có thể thêm nó vào `PATH` của bạn. Trên Linux, hộp thoại cài đặt sẽ làm việc này.

Lệnh này hiển thị một cuốn sách dưới dạng văn bản:

```
pb book.epub
```

Lệnh này chuyển đổi mọi tệp PDF trong một thư mục sang Markdown và đặt kết quả vào thư mục có tên `out`:

```
pb *.pdf --format markdown --output-dir out
```

Đây là những tùy chọn bạn có khả năng cần nhất, còn `pb --help` hiển thị phần còn lại:

* `-f` hoặc `--format`: `text`, `html` hoặc `markdown`.
* `-o` hoặc `--output`: Tệp cần ghi, dùng cho một tài liệu.
* `--output-dir`: Thư mục cần ghi vào, dùng cho nhiều tài liệu.
* `--force`: Thay thế các tệp đã có sẵn.
* `--files-from`: Chuyển đổi các tài liệu được liệt kê trong một tệp.
* `--pages`, `--lines` hoặc `--percent`: Chỉ chuyển đổi một phần, chẳng hạn `--pages 5-10,55`.
* `--ocr-image-pages`: Đọc các trang quét bằng OCR.
* `--layout`: Cách đọc các trang PDF: `automatic`, `columns`, `lines` hoặc `drawn-lines`.
* `--metadata`: Hiển thị tiêu đề, tác giả, v.v.
* `--password`: Mật khẩu của tài liệu.
* `--no-prompt`: Không bao giờ dừng lại để hỏi mật khẩu. Tùy chọn này dành cho các tập lệnh.
* `--list-formats`: Liệt kê mọi định dạng mà `pb` có thể đọc.

Bạn cũng có thể đưa liên kết web vào. Hãy đặt dấu ngoặc kép quanh liên kết có chứa `?` hoặc `&`.

## Nếu có sự cố xảy ra

### Báo cáo sự cố

Chọn Báo cáo sự cố từ menu Trợ giúp, rồi cho tôi biết bạn đang làm gì khi sự cố xảy ra. Paperback sẽ gửi nhật ký của mình trừ khi bạn bỏ chọn "Bao gồm nhật ký", và Xem trước sẽ hiển thị cho bạn mọi thứ sẽ được gửi đi. Hãy thêm địa chỉ email của bạn nếu bạn muốn nhận phản hồi. Nếu Paperback gặp sự cố và bị đóng đột ngột, ứng dụng sẽ đề nghị thực hiện việc này vào lần khởi động tiếp theo.

Bạn cũng có thể viết thư cho tôi qua [trang hỗ trợ](https://paperback.dev/support). Nếu sự cố nằm ở một cuốn sách cụ thể, hãy gửi kèm cuốn sách đó nếu có thể.

### JAWS và màn hình Braille

Nếu bạn dùng JAWS với màn hình Braille, bạn có thể thấy các đoạn văn dài bị cắt khi cuộn tiến. Lệnh đọc đoạn văn hiện tại cũng bị ảnh hưởng. Đây là lỗi trong cách JAWS xử lý điều khiển văn bản RICHEDIT50W, không phải lỗi của chính Paperback, và phải mất khá lâu mới có bản sửa, do Vispero không mấy hào hứng trong việc phản hồi các vấn đề liên quan đến phần mềm nguồn mở.

Giải pháp khắc phục đến từ nhóm thảo luận JAWS, sau nhiều tháng chờ đợi. Chỉnh sửa `paperback.jcf` và đặt "Braille Presentation and Panning" thành "Always use DOM if available". Đồng thời bật "Pan Text by Paragraph", nếu không màn hình của bạn sẽ vẫn ở nguyên trên cùng một đoạn văn.

### JAWS không đọc các thông báo của Paperback

Nếu JAWS không nói gì khi bạn nhấn `H` trong tài liệu không có tiêu đề, hãy nhấn `Insert+6` khi Paperback đang mở để vào Settings Center. Tìm kiếm "notification" và chọn "Enable accessible notification events". Thay đổi này chỉ áp dụng cho Paperback.

### Tệp không mở được

* Nếu Paperback không nhận biết được loại tệp, ứng dụng sẽ hỏi bạn muốn mở tệp theo cách nào.
* Nếu tài liệu có mật khẩu, Paperback sẽ yêu cầu nhập mật khẩu.
* Paperback không thể mở sách có DRM, bao gồm hầu hết sách Kindle.

### Cập nhật

Paperback kiểm tra cập nhật khi khởi động. Nếu bạn từ chối một bản cập nhật, Paperback sẽ đợi 12 giờ trước khi hỏi lại. Bạn có thể thay đổi điều này, hoặc tắt nó, trong tab Chung của Cài đặt. Trợ giúp > Kiểm tra cập nhật luôn luôn kiểm tra.

## Các ngôn ngữ được hỗ trợ

Paperback có tiếng Anh và các ngôn ngữ dưới đây. Nếu bạn muốn thêm ngôn ngữ của mình hoặc cải thiện một ngôn ngữ, hãy đọc [hướng dẫn dịch thuật](https://paperback.dev/translations).

* Tiếng Bosnia
* Tiếng Séc
* Tiếng Hà Lan
* Tiếng Phần Lan
* Tiếng Pháp
* Tiếng Đức
* Tiếng Hungary
* Tiếng Nhật
* Tiếng Ba Lan
* Tiếng Bồ Đào Nha (Brazil)
* Tiếng Nga
* Tiếng Trung giản thể
* Tiếng Serbia
* Tiếng Tây Ban Nha
* Tiếng Ukraina
* Tiếng Việt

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
