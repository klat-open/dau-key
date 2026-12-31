//! Danh sách có sẵn, soạn riêng cho Dấu Key.

/// Âm tiết không có trong tiếng Việt phổ thông vì lẫn hỏi với ngã; đổi thanh thì đúng. Đã sắp xếp.
pub const WRONG_TONE: &[&str] = &[
    "biễn", "buỗi", "bãng", "bỡi", "chuyễn", "chĩ", "cãm", "cũa", "cữa", "diển", "dể", "giử", "giửa", "gữi", "hiễn", "hiễu", "hõi", "hảng", "hảy", "khoãng", "khõi", "kiễm", "kễ", "lổi", "miển", "muổi", "mổi", "nguyển", "ngưởng", "nhõ", "nhửng", "phãi", "phẫm", "quã", "quãn", "sãn", "sữ", "thẵng", "thễ", "trã", "trưỡng", "tuyễn", "tuỗi", "tưỡng", "xưỡng", "điễm", "đãm",
];

/// Viết tắt khi nhắn tin.
pub const CHAT: &str = "ko=không\nk=không\nkh=không\nhok=không\nhem=không\ndc=được\nđc=được\nvs=với\ncx=cũng\ncug=cũng\nmk=mình\nmn=mọi người\nng=người\nny=người yêu\nck=chồng\nvk=vợ\nntn=như thế nào\nnnao=như thế nào\nbh=bây giờ\nbg=bây giờ\nbn=bao nhiêu\nbt=bình thường\nbik=biết\nbit=biết\nlm=làm\nms=mới\nnc=nói chuyện\nnch=nói chuyện\nnt=nhắn tin\nns=nói\nnhg=nhưng\nnhiu=nhiều\nnx=nữa\nr=rồi\nrui=rồi\nroi=rồi\ntrc=trước\ntg=thời gian\nthik=thích\nthg=thằng\ntl=trả lời\nvn=Việt Nam\nwa=qua\nwá=quá\nz=vậy\nj=gì\ngj=gì\nđt=điện thoại\ndt=điện thoại\nđk=đăng ký\ncty=công ty\ncv=công việc\ngđ=gia đình\nhn=hôm nay\nhqua=hôm qua\nhs=học sinh\nsv=sinh viên\ngv=giáo viên\nxl=xin lỗi\nxhoi=xã hội\ncmsn=chúc mừng sinh nhật\ncamon=cảm ơn\nngta=người ta\nđag=đang\nđg=đang\nkq=kết quả\nqtrong=quan trọng\nvd=ví dụ\n";

/// Ký hiệu gõ theo tên LaTeX.
pub const SYMBOLS: &str = "\\alpha=α\n\\beta=β\n\\gamma=γ\n\\delta=δ\n\\epsilon=ε\n\\theta=θ\n\\lambda=λ\n\\mu=μ\n\\pi=π\n\\rho=ρ\n\\sigma=σ\n\\tau=τ\n\\phi=φ\n\\omega=ω\n\\sum=∑\n\\prod=∏\n\\int=∫\n\\sqrt=√\n\\infty=∞\n\\partial=∂\n\\nabla=∇\n\\pm=±\n\\times=×\n\\div=÷\n\\leq=≤\n\\geq=≥\n\\neq=≠\n\\approx=≈\n\\equiv=≡\n\\in=∈\n\\notin=∉\n\\subset=⊂\n\\cup=∪\n\\cap=∩\n\\emptyset=∅\n\\forall=∀\n\\exists=∃\n\\to=→\n\\leftarrow=←\n\\leftrightarrow=↔\n\\implies=⇒\n\\iff=⇔\n\\cdot=·\n\\ldots=…\n\\deg=°\n\\euro=€\n\\pound=£\n\\copy=©\n\\reg=®\n\\tm=™\n\\sec=§\n\\check=✓\n\\star=★\n";
