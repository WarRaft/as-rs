// Statements and expressions.
funcdef bool Pred(int);

class Point {
    int x, y;
    Point() {}
    Point(int x, int y) { this.x = x; this.y = y; }
    Point opAdd(const Point &in o) const { return Point(x + o.x, y + o.y); }
}

int sum(array<int>@ a) {
    int s = 0;
    for (uint i = 0; i < a.length(); i++)
        s += a[i];
    return s;
}

void statements() {
    int a = 1, b = 2;
    auto c = 1.5f;
    double d = .5;
    float e = 1e10;
    int h = 0xFF + 0b1010 + 0o17 + 0d42;
    Point p(1, 2);
    Point q = p + Point(3, 4);
    Point@ handle = @q;
    @handle = null;
    bool same = handle is null || handle !is @q;
    if (a < b) a = b; else if (a > b) b = a; else {}
    while (a > 0) { a--; if (a == 5) break; else continue; }
    do { b++; } while (b < 10);
    for (int i = 0, j = 10; i < j; i++, j--) {}
    for (;;) { break; }
    switch (a) {
        case 1:
        case 2:
            b = 3;
            break;
        default:
            b = 4;
    }
    try { b = a / 1; } catch { b = 0; }
    int t = a > b ? a : b;
    t = a ** 2;
    t <<= 1; t >>= 1; t >>>= 1; t <<<= 1; t **= 2;
    bool x = a == b ^^ a != b;
    bool y = not (a < b) and true or false xor true;
    int bits = a & b | ~a ^ b << 1 >> 1 >>> 1 <<< 1;
    Pred@ pr = function(v) { return v > 0; };
    Pred@ pr2 = function(int v) { return v < 0; };
    array<int> arr = {1, 2, 3};
    array<array<int>> grid = {{1, 2}, {3}};
    int len = arr.length();
    string s = """heredoc
line""";
    string s2 = 'single' + "double\n";
    float f = float(a) + float(b);
    Point@ cp = cast<Point>(handle);
    -a; +a; !same; ++a; --a; a++; a--;
    { int inner = 1; inner++; }
}
