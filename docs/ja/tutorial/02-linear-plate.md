# 第2部: 1つの振動子から振動板へ

1つの振動子は純粋な音叉のように響きます。一方、小さなベルやシンバル、平らなゴングといった金属板は、互いに整数倍では*ない*周波数をもつ**何百ものモードで同時に振動**します。

この章では、先ほどの1つの振動子を48モードの振動板バンクへと拡張し、現実的なマレットの打撃を加えて、最初の金属的な楽器の音を鳴らしてみましょう。

## 1. 長方形板の固有モード

薄い平らな板の微小な横振動 $w(x, y, t)$ は、キルヒホッフ・ラブ（Kirchhoff–Love）の重調和波動方程式に従います。

$$
\frac{\partial^2 w}{\partial t^2} + D\,\nabla^4 w = F(x, y, t)
$$

アスペクト比 $\alpha = L_y / L_x$ をもち、周囲が単純支持された（端の上下変位は固定されているが傾きは自由な）長方形の板では、空間固有関数は整数 $m, n \in \{1, 2, 3, \dots\}$ で添字づけられたサイン波の積になります。

$$
\Phi_{mn}(x, y) = \sin(m\pi x)\,\sin(n\pi y), \qquad x, y \in [0, 1]
$$

そして固有周波数は、モード番号の**2乗**に従って増加します。

$$
f_{mn} = f_0 \cdot \frac{m^2 + n^2 / \alpha^2}{1 + 1 / \alpha^2}
$$

ここで $f_0 = f_{11}$ は基本周波数です。

$f_{mn}$ が（弦のように $m$ ではなく）$m^2 + n^2/\alpha^2$ に依存するため、部分音は**非調和（inharmonic）**になり、密に並びます。$\alpha = 1.37$ の場合、低い方からの周波数比は次のようになります。

```text
1.00x, 2.04x, 2.96x, 3.78x, 4.00x, 5.74x, 6.21x, 6.22x ...
```

この非調和性こそが、弦を弾いた音ではなく*金属*として瞬時に聴き分けられる理由です。

## 2. モード分解：入力の射影と出力の合成

板の動きを、各モード形状の重み付き和として書き表します。

$$
w(x, y, t) = \sum_{i=1}^{M} q_i(t)\,\Phi_i(x, y)
$$

固有関数 $\Phi_i$ は互いに直交しているため、この和を板の偏微分方程式に代入すると、方程式は $M$ 個の**完全に独立した**振動子へと分解されます。それぞれが第1部で作った振動子とまったく同じ形です。

$$
\ddot{q}_i + 2\sigma_i \dot{q}_i + \omega_i^2 q_i = e_i\, f(t)
$$

2次元の板と各1次元振動子をつなぐのが、次の2種類の幾何学的な重みです。

1. **打撃重み（strike weight）** $e_i = \Phi_i(x_s, y_s)$：位置 $(x_s, y_s)$ への打撃がモード $i$ をどれだけ強く励振するかを表します。$\Phi_i(x_s, y_s) = 0$ となる*節線（nodal line）*の上を叩くと、そのモードはまったく鳴りません！
2. **ピックアップ重み（pickup weights）** $o_{L,i} = \Phi_i(x_L, y_L)$ と $o_{R,i} = \Phi_i(x_R, y_R)$：板の上の異なる2点で速度を読み取ることで、追加のフィルターなしで自然な**ステレオ音像**が得られます。

## 3. 周波数に依存する減衰

実際の金属は、高周波ほど速くエネルギーを失います（熱弾性損失および空気放射損失）。すべてのモードに同じ $T_{60}$ を与える代わりに、減衰率 $\sigma(f)$ を $0\text{ Hz}$ と $5\text{ kHz}$ の間で線形補間します。

$$
\sigma(f) = \sigma_0 + (\sigma_{5\text{k}} - \sigma_0)\frac{f}{5000}
$$

$T_{60}(0) = 8\text{ s}$、$T_{60}(5\text{ kHz}) = 1.5\text{ s}$ とすると、高域の部分音はアタック時に一瞬きらめいて消え、低域の響きが長く余韻を残します。

## 4. マレットの接触パルス

第1部では1サンプルのインパルスを使いましたが、これは全帯域で完全に平坦なスペクトルをもちます——顕微鏡レベルの細い鉄針で金属を突くようなものです。実際のマレットは、ある時間 $T$（硬い木製ビーターで約 0.3 ms、柔らかいフェルト製ゴングマレットで 4〜8 ms）だけ板に接触し続けます。

この接触力を、滑らかな2乗サインパルス（raised-sine pulse）でモデル化します。

$$
f(t) = \begin{cases} F \sin^2\!\left(\dfrac{\pi t}{T}\right), & 0 \le t \le T \\ 0, & \text{otherwise} \end{cases}
$$

このパルスのスペクトルは $f \approx 2/T$ を超えると急激に減衰します。

- **0.3 ms（硬いビーター）**：5 kHz を超える帯域までしっかりエネルギーを届ける——明るく澄んだアタック。
- **4.0 ms（柔らかいフェルトマレット）**：1 kHz より上にはほとんどエネルギーが入らない——暗くこもった打撃音。

```rust
let force = if n < pulse_len {
    let s = (PI * n as f32 / pulse_len as f32).sin();
    (s * s) / pulse_len as f32
} else {
    0.0
};
```

## 5. コードを実行する

[`crates/dora-tutorial/examples/02_linear_plate.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-tutorial/examples/02_linear_plate.rs) を実行します。

```bash
cargo run --release -p dora-tutorial --example 02_linear_plate
```

出力は次のとおりです。

```text
First 8 plate modes (f0 = 180 Hz, alpha = 1.37):
  mode  0:   180.0 Hz (ratio  1.00x), strike weight = +0.881
  mode  1:   367.7 Hz (ratio  2.04x), strike weight = +0.492
  mode  2:   532.3 Hz (ratio  2.96x), strike weight = +0.700
  mode  3:   680.5 Hz (ratio  3.78x), strike weight = -0.607
  mode  4:   720.0 Hz (ratio  4.00x), strike weight = +0.391
  mode  5:  1032.8 Hz (ratio  5.74x), strike weight = -0.482
  mode  6:  1118.5 Hz (ratio  6.21x), strike weight = -0.830
  mode  7:  1119.5 Hz (ratio  6.22x), strike weight = -0.325
Wrote out/tutorial/02_plate_soft.wav (mallet = 4 ms)
Wrote out/tutorial/02_plate_hard.wav (mallet = 0.3 ms)
```

両方の音声ファイルを聴き比べてみてください。

- `02_plate_hard.wav` は、キレのある金属的なベルやチャイムのように響きます。
- `02_plate_soft.wav` は、暗くこもったうなりのような音になり、**どれだけ強く叩いても決して明るくなりません**！

なぜでしょうか？線形システムではモード同士がやり取りできないからです。打撃力を10倍にしても、スペクトルもピッチもまったく同じまま音量が10倍になるだけです。

ベルをゴングへと変えるには、**非線形性**が必要です。

## 試してみよう

- `strike_pos` を `(0.5, 0.5)`（板のど真ん中）に変えてみましょう。偶数 $m$ または偶数 $n$ のモードがすべて `strike weight = 0.000` になり、音がずっと空洞っぽくなります！
- `alpha` を `1.37` から `1.0`（正方形の板）に変えると、$(m, n)$ と $(n, m)$ のペアがまったく同じ周波数に重なることが確認できます。

次は **[第3部 — 非線形性とピッチグライド](03-pitch-glide.md)** です。
