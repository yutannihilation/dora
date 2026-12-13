# 前提知識と数学入門

このページは、チュートリアル各章の背景にある物理と数学をやさしく整理したリファレンスです。始める前にすべてを暗記する必要はありません——最初にざっと目を通しても構いませんし、見慣れない記号や式変形が出てきたときにいつでもここへ戻ってきてください。

---

## 第1部: バネにつながれた1つの質点 { #part-1-a-single-mass-on-a-spring }

[第1部](01-mass-spring.md) を読む前に、数式をすんなり理解するための記号ルールと4つの基本アイデアを確認しておきましょう。

### 記号早見表

物理モデリング音響では、高校物理や一般的なプログラミングから来た人にとって少し見慣れない記号がいくつか登場します。

| 記号 | このチュートリアルでの意味 | 注意点 |
|---|---|---|
| $q(t)$ | 時刻 $t$ における静止位置からの変位 | $q$ は「位置」と考えてください。 |
| $\dot{q},\; \ddot{q}$ | 速度（$\frac{dq}{dt}$）と加速度（$\frac{d^2 q}{dt^2}$） | 文字の上のドットは**時間微分**を意味します（ニュートン記法）。 |
| $f$ | 周波数（Hz、1秒あたりの振動回数） | $f(t)$ と混同しないように注意！ |
| $f(t)$ | 時刻 $t$ に加わる外力（駆動力） | $(t)$ が付いています（離散時間では $f^n$）。マレットの打撃をイメージしてください。 |
| $\omega$ | 角周波数、$\omega = 2\pi f$（rad/s） | $2\pi$ ラジアン ＝ 1周期です。 |
| $k$ | **サンプル周期**、$k = 1/f_s$（秒） | バネ定数では**ありません**！下の注記を参照。 |
| $q^n$ | サンプル $n$ における変位、すなわち $q(nk)$ | 上付き文字 $n$ は**時間ステップの添字**であり、べき乗（$q$ の $n$ 乗）ではありません。 |
| $\kappa$ | 離散バネ剛性係数 | ギリシャ文字の*カッパ*。$k$ を時間ステップに譲るため、バネ剛性の代わりに使います。 |

!!! note "なぜバネ定数ではなく時間ステップに $k$ を使うのか？"
    入門物理学では普通、バネ定数に $k$、時間刻みに $\Delta t$ を使います。一方、有限差分による音響合成の分野（Stefan Bilbao 著 *Numerical Sound Synthesis* の流儀）では、秒単位の時間ステップを **$k = 1/f_s$**（したがって時刻 $t = n \cdot \Delta t = nk$）と書き、剛性には **$\omega^2$** や **$\kappa$** を使うのが標準的な慣例です。

---

### 1. ニュートンの運動の第2法則と、質量 $m$ が消える理由

ニュートンの第2法則は $ma = F_{\text{total}}$ です。バネ（剛性 $K$）とダンパー（減衰係数 $c$、空気抵抗のようなもの）につながれた質量 $m$ の質点に、外力 $F_{\text{ext}}(t)$ が働くとき、運動方程式は次のようになります。

$$
m\ddot{q}(t) = \underbrace{-K\,q(t)}_{\text{バネの復元力}} \underbrace{-\; c\,\dot{q}(t)}_{\text{減衰力}} + \underbrace{F_{\text{ext}}(t)}_{\text{外力}}
$$

- バネは変位と**逆向き**に引っ張ります（$-Kq$）。
- ダンパーは速度と**逆向き**に押し返し（$-c\dot{q}$）、振動を徐々に弱めます。
- $F_{\text{ext}}(t)$ は外部から加えられる力——たとえばマレットでゴングを叩く力です。1サンプルだけのインパルスでも、数ミリ秒続く滑らかな接触パルスでも、まだ響いている最中の連打でも同じ式で扱えます。

$q$ を含む項をすべて左辺へ移します。

$$
m\ddot{q}(t) + c\,\dot{q}(t) + K\,q(t) = F_{\text{ext}}(t)
$$

ここで**両辺を $m$ で割ります**（質量を $m = 1$ に正規化するのと同じです）。

$$
\ddot{q}(t) + \underbrace{\frac{c}{m}}_{2\sigma}\dot{q}(t) + \underbrace{\frac{K}{m}}_{\omega^2}q(t) = \underbrace{\frac{F_{\text{ext}}(t)}{m}}_{f(t)}
$$

これにより、第1部の正規化された方程式が得られます。

$$
\ddot{q}(t) + 2\sigma \dot{q}(t) + \omega^2 q(t) = f(t)
$$

音響合成ではピッチ（$\omega$）と減衰率（$\sigma$）だけでモードの響きが完全に決まるため、$m = 1$ と固定することで不要なパラメーターを省けます。

#### $T_{60}$ とは何か？

音響学では、音の減衰の速さを **$T_{60}$**——音圧レベルが **60 dB** 下がるまでにかかる秒数——で表します。

- **$-20\text{ dB}$** ごとに振幅は $1/10$ になるため、**$-60\text{ dB}$** は振幅が $1/10^3 = 1/1000$ になることを意味します。
- エネルギーは振幅の2乗に比例するので、$-60\text{ dB}$ でエネルギーは $1/1000^2 = 1/10^6$（100万分の1）になります。
- 減衰振動子の振幅は $e^{-\sigma t}$ に従って減衰するため、$e^{-\sigma T_{60}} = 1/1000$ と置くと $\sigma = \ln(1000) / T_{60} \approx 6.9078 / T_{60}$ が得られます。

---

### 2. 時間方向の離散化と中心差分

コンピューターは連続時間 $t$ を直接は扱えません。代わりに、サンプル周期 $k = 1/f_s$（$f_s = 48{,}000\text{ Hz}$ なら $k \approx 20.8\text{ }\mu\text{s}$）ごとに並んだ時刻 $t = nk$ における値 $\dots, q^{n-1}, q^n, q^{n+1}, \dots$ を計算します。

離散サンプルから微分を近似するのが**有限差分（finite differences）**です。

- **前進差分（forward difference）**：$\dfrac{q^{n+1} - q^n}{k}$（現在と1ステップ先を使う）
- **後退差分（backward difference）**：$\dfrac{q^n - q^{n-1}}{k}$（1ステップ前と現在を使う）
- **中心差分（centered difference）**：$\dfrac{q^{n+1} - q^{n-1}}{2k}$（サンプル $n$ の前後で対称）

#### なぜ2階微分では半整数ステップを使うのか

加速度 $\ddot{q}$ は速度の変化率です。もっとも単純な速度の推定値が時間軸上のどこに位置するか見てみましょう。

```text
position q :    n-1             n             n+1
                 ●──────────────●──────────────●
velocity v :           n-1/2          n+1/2
                         ▲──────────────▲
accel.   a :                    n
                                ★
```

- $q^n$ と $q^{n+1}$ の間の傾きは、そのちょうど真ん中 **$n + \frac{1}{2}$** に位置します：
  $v^{n+\frac{1}{2}} \approx \dfrac{q^{n+1} - q^n}{k}$
- $q^{n-1}$ と $q^n$ の間の傾きは **$n - \frac{1}{2}$** に位置します：
  $v^{n-\frac{1}{2}} \approx \dfrac{q^n - q^{n-1}}{k}$
- これら2つの速度（間隔はちょうど $k$ 秒）の差を取ると、ぴったり整数ステップ **$n$** の上に戻ってきます。

$$
\ddot{q}(nk) \approx \frac{v^{n+\frac{1}{2}} - v^{n-\frac{1}{2}}}{k}
= \frac{q^{n+1} - 2q^n + q^{n-1}}{k^2}
$$

分子 $q^{n+1} - 2q^n + q^{n-1} = (q^{n+1} - q^n) - (q^n - q^{n-1})$ は**2階差分**（差分の差分）と呼ばれます。単位も、位置 $[\text{m}]$ を $k^2$ $[\text{s}^2]$ で割るので加速度 $[\text{m/s}^2]$ になって整合しています。

!!! tip "なぜ $n+1$ と $n-1$ の速度の差を取らないのか？"
    整数ステップの中心速度を2回適用すると $(q^{n+2} - 2q^n + q^{n-2}) / (4k^2)$ になります。これには3つの欠点があります：2ステップ先（$q^{n+2}$）まで必要になること、刻み幅が2倍になって誤差が4倍に増えること、そして偶数サンプルと奇数サンプルが完全に分離してしまうことです。半整数ステップを使うことで、隣り合う3サンプル $q^{n-1}, q^n, q^{n+1}$ の中にコンパクトに収まります。

#### なぜ中心差分は精度が高いのか（テイラー展開）

$t = nk$ のまわりで $q(t \pm k)$ をテイラー展開します。

$$
\begin{aligned}
q^{n+1} &= q^n + k\dot{q}^n + \frac{k^2}{2}\ddot{q}^n + \frac{k^3}{6}\dddot{q}^n + \cdots \\
q^{n-1} &= q^n - k\dot{q}^n + \frac{k^2}{2}\ddot{q}^n - \frac{k^3}{6}\dddot{q}^n + \cdots
\end{aligned}
$$

- 2式を**引く**：偶数次の項が打ち消し合い $\implies \dot{q}^n = \dfrac{q^{n+1} - q^{n-1}}{2k} + O(k^2)$。
- 2式を**足す**：奇数次の項が打ち消し合い $\implies \ddot{q}^n = \dfrac{q^{n+1} - 2q^n + q^{n-1}}{k^2} + O(k^2)$。

対称性のおかげで1次の誤差項が自動的に消えるため、刻み幅 $k$ を半分にすると誤差は $2$ 分の1ではなく **$4$ 分の1** に減ります。

---

### 3. オイラーの公式、複素正弦波、ナイキスト周波数

第1部では、離散振動子が厳密に周波数 $f$ で鳴るための係数 $\kappa$ を求めるために、減衰なしの方程式へ $q^n = e^{i\omega k n}$ を代入しました。なぜ $\cos(\omega k n)$ ではなく虚数指数関数を使うのでしょうか？

#### オイラーの公式

$$
e^{i\theta} = \cos\theta + i\sin\theta
$$

幾何学的には、$e^{i\theta}$ を掛けることは単位円上の点を角度 $\theta$ だけ**回転**させる操作です。その実部がコサイン波、虚部がサイン波になっています。

次の2つの性質のおかげで、離散時間の計算が劇的に楽になります。

1. **時間のシフトが単なる掛け算になる：**
    $q^{n+1} = e^{i\omega k (n+1)} = e^{i\omega k} \cdot e^{i\omega k n}$ となるため、共通因数 $e^{i\omega k n}$ を方程式全体からそのまま割り落とせます。

2. **逆向きの回転を足すとコサインが戻る：**
    $e^{-i\theta} = \cos\theta - i\sin\theta$ なので、足し合わせると虚部が打ち消し合います。

    $$
    e^{i\theta} + e^{-i\theta} = 2\cos\theta
    $$

これを半角の公式 $1 - \cos\theta = 2\sin^2(\theta/2)$ と組み合わせると、$2 - 2\cos(\omega k)$ が $\kappa = 4\sin^2(\omega k / 2)$ になります（$\sin^2$ で書いておくことで、$\omega k$ が非常に小さく $\cos(\omega k) \approx 1$ となるときの浮動小数点の桁落ちも防げます）。

#### ナイキスト周波数（$f_s / 2$）

サンプリング周波数 $f_s$ のデジタルオーディオで、折り返しなく表現できる最高周波数が**ナイキスト周波数** $f_s / 2$ です（1周期あたり2サンプル。たとえば $f_s = 48\text{ kHz}$ なら $24\text{ kHz}$）。

表現可能な任意の周波数 $0 < f < f_s / 2$ に対して、角度 $\frac{\pi f}{f_s}$ は必ず $0$ と $\frac{\pi}{2}$（90°）の間に収まるため、$0 < \sin^2\!\left(\frac{\pi f}{f_s}\right) < 1$、したがって **$0 < \kappa < 4$** が自動的に保証されます。

---

### 4. 力学的エネルギーと離散エネルギー

連続時間の物理では、バネにつながれた質点（$m = 1$）の全機械的エネルギーは運動エネルギーと位置エネルギーの和です。

$$
E(t) = \underbrace{\frac{1}{2}\dot{q}^2}_{\text{運動エネルギー}} + \underbrace{\frac{1}{2}\omega^2 q^2}_{\text{位置エネルギー}}
$$

減衰や外力がなければ $E(t)$ は永遠に一定であり、減衰があれば減少する一方です。

コンピューターシミュレーションでは、不適切な数値解法（前進オイラー法など）を選ぶと、毎サンプルごとに誤って**偽のエネルギーを注入**してしまい、音が無限大へ発散してしまうことがあります。私たちのスキームが決して発散しないことを証明するため、対応する**離散エネルギー**を次のように定義します。

$$
E^{n+\frac{1}{2}} = \underbrace{(q^{n+1} - q^n)^2}_{\text{運動 } \propto\, (k\dot{q})^2} + \underbrace{\kappa\, q^{n+1} q^n}_{\text{位置 } \propto\, (\omega k)^2 q^2}
$$

速度項 $q^{n+1} - q^n$ がサンプル $n$ と $n+1$ のちょうど中間に位置するため、半整数の添字 $n + \frac{1}{2}$ が付いています。

次の2つの性質が揃うことで、**発散しないことの数学的な保証**が得られます。

1. **$0 < \kappa < 4$ のとき常に非負：**
    $q$ がゼロを横切るとき $q^{n+1} q^n$ は負になり得ますが、式全体は2つの平方の和として書き換えられます。

    $$
    E^{n+\frac{1}{2}} = \left(1 - \frac{\kappa}{4}\right)(q^{n+1} - q^n)^2 + \frac{\kappa}{4}(q^{n+1} + q^n)^2 \ge 0
    $$

    $0 < \kappa < 4$ のとき両方の係数が正なので、$E$ が負になることは決してありません。

2. **減衰損失と外力の仕事だけで変化する：**
    外力 $f^n$ を含めた場合、1ステップのエネルギー変化は次のとおりです。

    $$
    E^{n+\frac{1}{2}} - E^{n-\frac{1}{2}} = \underbrace{-\sigma k\,(\Delta^n)^2}_{\text{減衰損失 } \le 0} + \underbrace{f^n \Delta^n}_{\text{外力がする仕事}}
    $$

    - マレットが押している間（$f^n \ne 0$）は、エネルギーが注入されます（仕事 ＝ 力 × 変位）。振動子がまだ鳴っている最中でも、まったく同じ更新式で連打できます。
    - 外力が止んだ瞬間（$f^n = 0$）から、エネルギーは**減少するのみ**（$\sigma = 0$ なら一定）になります。$E \ge 0$ かつ増加しないため、$q$ は数学的に有限の範囲に閉じ込められ、決して発散できません。

---

### 参考サイト・動画・読み物

#### 調和振動子と微分方程式
- **[3Blue1Brown — *Differential equations, a tourist's guide* (YouTube)](https://www.youtube.com/watch?v=p_di4Zn4wz4)** — 2階常微分方程式（振り子・バネ・位相空間）を視覚的・直感的に解説する入門動画（英語）。補助ノートは [3blue1brown.com](https://www.3blue1brown.com/topics/differential-equations)。
- **[Steve Brunton — *Example Second-Order ODE: Spring-Mass-Damper* (YouTube)](https://www.youtube.com/watch?v=r1eWerqrcqo)** — $F = ma$ から減衰バネ・質点系の方程式を明快に板書で導出（英語）。
- **[Paul's Online Math Notes — Mechanical Vibrations](https://tutorial.math.lamar.edu/Classes/DE/Vibrations.aspx)** — 非減衰・減衰・強制振動のバネ質点系を例題付きで段階的に解説（英語）。
- **[Wikipedia — Harmonic oscillator](https://en.wikipedia.org/wiki/Harmonic_oscillator)**（日本語版：[調和振動子](https://ja.wikipedia.org/wiki/%E8%AA%BF%E5%92%8C%E6%8C%AF%E5%8B%95%E5%AD%90)）— 標準的な記法と公式の手軽なリファレンス。

#### 有限差分と数値解析
- **[Steve Brunton — *Numerical Differentiation with Finite Difference Derivatives* (YouTube)](https://www.youtube.com/watch?v=9fGaTU1-f-0)** — 前進・後退・中心差分の違いと、中心差分が $O(k^2)$ 精度になる理由を視覚的に解説（英語）。
- **[Steve Brunton — *Numerical Differentiation: Second Derivatives and Differentiating Data* (YouTube)](https://www.youtube.com/watch?v=dKyqCPjhv0I)** — 2階差分 $(q^{n+1} - 2q^n + q^{n-1}) / k^2$ を扱う続編（英語）。
- **[Python Numerical Methods (UC Berkeley) — Finite Difference Approximating Derivatives](https://pythonnumericalmethods.studentorg.berkeley.edu/notebooks/chapter20.02-Finite-Difference-Approximating-Derivatives.html)** — 初心者向けのテキストとテイラー展開による誤差解析（英語）。
- **[Wikipedia — Finite difference](https://en.wikipedia.org/wiki/Finite_difference)**（日本語版：[有限差分](https://ja.wikipedia.org/wiki/%E6%9C%89%E9%99%90%E5%B7%AE%E5%88%86)）— 1階および高階差分公式の早見表。

#### オイラーの公式・正弦波・デジタルオーディオの基礎
- **[3Blue1Brown — *The Physics of Euler's Formula* (YouTube)](https://www.youtube.com/watch?v=-j8PzkZ70Lg)** — $e^{i\omega t}$ をバネと質点の運動へ直接結びつけ、複素指数関数が振動の自然な言語である理由を解説（英語）。
- **[BetterExplained — Intuitive Understanding of Euler's Formula](https://betterexplained.com/articles/intuitive-understanding-of-eulers-formula/)** — $e^{i\theta} = \cos\theta + i\sin\theta$ が円を描く理由を明快に図解する記事（英語）。
- **[Julius O. Smith III — Euler's Formula (*Mathematics of the DFT*)](https://ccrma.stanford.edu/~jos/mdft/Euler_s_Formula.html)** — 音響 DSP の視点からオイラーの公式と複素正弦波を簡潔に解説（英語）。
- **[Monty Montgomery (Xiph.org) — *Digital Show & Tell* (YouTube)](https://www.youtube.com/watch?v=cIQ9IXSUzuM)** — 実機を使ったデジタルサンプリングとナイキスト周波数（$f_s / 2$）の名実演動画（英語）。
- **[Wikipedia — Nyquist frequency](https://en.wikipedia.org/wiki/Nyquist_frequency)** & **[Reverberation ($RT_{60}$)](https://en.wikipedia.org/wiki/Reverberation#RT60)** — $f_s / 2$ の限界と 60 dB 減衰時間の基礎リファレンス。

#### 物理モデリング音響合成
- **[Silvin Willemsen (ADC 2024) — *Challenges in Real-Time Physical Modelling for Sound Synthesis* (YouTube)](https://www.youtube.com/watch?v=6MCS34QsyDQ)** — FDTD やバネ質点モデルをリアルタイム音声プラグインへ実装する実践講演（英語）。
- **[Silvin Willemsen (Baby Audio) — *The Science Behind Atoms* (YouTube)](https://www.youtube.com/watch?v=AXaq4UhevU4)** — 商用バネ質点物理モデリング・シンセサイザーの仕組みを分かりやすく解説（英語）。
- **[Julius O. Smith III — *Physical Audio Signal Processing* (CCRMA, Stanford)](https://ccrma.stanford.edu/~jos/pasp/)** — バネ質点モデル、有限差分法、楽器のモーダルシンセシスを網羅した無料オンライン教科書（英語）。

---

## 第2部: 1つの振動子から振動板へ { #part-2-from-one-oscillator-to-a-vibrating-plate }

[第2部](02-linear-plate.md) を読む前に、2次元に振動する金属板を「独立した第1部の振動子の集まり」へ変換するための新しい記号と5つの基本アイデアを整理しておきます。

### 記号早見表

| 記号 | このチュートリアルでの意味 | 注意点 |
|---|---|---|
| $w(x, y, t)$ | 板の横（面外）方向の変位 | 時刻 $t$ だけでなく**空間座標** $(x, y)$ にも依存します。 |
| $\nabla^2,\; \nabla^4$ | ラプラシアン（$\frac{\partial^2}{\partial X^2} + \frac{\partial^2}{\partial Y^2}$）と重調和演算子 $(\nabla^2)^2$ | $\nabla^4$ は**4階**の空間微分（曲げ剛性）を取ります。 |
| $D$ | 曲げ剛性（flexural rigidity）パラメーター | 板の曲げに対する硬さを決めます。 |
| $\alpha$ | 長方形のアスペクト比、$\alpha = L_y / L_x$ | $\alpha = 1$ は正方形。無理数に近い比（例：$1.37$）にするとモードの重なりを避けられます。 |
| $m, n$ | $x$ 方向・$y$ 方向のモード番号（$1, 2, 3, \dots$） | 各辺に沿って半波がいくつ並ぶかを数えます。 |
| $\Phi_{mn}(x, y)$ | 空間モード形状（固有関数）、$\sin(m\pi x)\sin(n\pi y)$ | 空間に固定されたパターンで、時間には依存**しません**。 |
| $q_i(t)$ | モード座標（時刻 $t$ におけるモード $i$ の振幅） | 第1部の $q(t)$ とまったく同じ役割を、モードごとに1つずつ持ちます。 |
| $e_i$ | 打撃重み、$\Phi_i(x_s, y_s)$ | 点 $(x_s, y_s)$ への打撃がモード $i$ をどれだけ励振するか。 |
| $o_{L,i},\; o_{R,i}$ | 左右のピックアップ重み、$\Phi_i(x_L, y_L)$ と $\Phi_i(x_R, y_R)$ | 左右それぞれの聴取点にモード $i$ がどれだけ現れるか。 |

!!! note "ここでも $k$ に注意！"
    第1部では $k = 1/f_s$ は離散時間ステップを意味しました。以下の連続体の波動・板の導出では、教科書では慣例的に**波数**（空間周波数、$2\pi / \text{波長}$）に **$k$**（や $k_x, k_y$）を使います。時間ステップ $k = 1/f_s$ と衝突しないよう、以下では連続体の波数に $\beta$ を使います。

---

### 1. $\Phi_{mn}(x, y) = \sin(m\pi x)\sin(n\pi y)$ はどこから来るのか（ナビエ解）

[第2部](02-linear-plate.md) の式 $\Phi_{mn}(x, y) = \sin(m\pi x)\sin(n\pi y)$ は、音響学と弾性力学でもっとも有名な解析解の1つで、**単純支持された長方形板に対するナビエ解（Navier's solution）**と呼ばれます。

長方形領域 $X \in [0, L_x]$、$Y \in [0, L_y]$ 上の自由なキルヒホッフ・ラブ平板方程式（$F = 0$）から、次のように導かれます。

1. **時間と空間を分離する：**
    単一の定在波モード $w(X, Y, t) = \Phi(X, Y)\cos(\omega t)$ を仮定します。時間微分 $\partial^2 / \partial t^2$ が $-\omega^2$ に変わり、純粋に空間だけの固有値問題が残ります。

    $$
    D\,\nabla^4 \Phi = \omega^2 \Phi \quad \Longleftrightarrow \quad \nabla^4 \Phi = \beta^4 \Phi \qquad \left(\beta^4 = \frac{\omega^2}{D}\right)
    $$

2. **単純支持の境界条件を適用する：**
    「単純支持」とは、端が上下に動けないようピンで留められており（$\Phi = 0$）、一方で傾きは自由（曲げモーメントがゼロ）であることを意味します。辺 $X = 0, L_x$ に沿って常に $\Phi = 0$ なので $\partial^2 \Phi / \partial Y^2 = 0$ となり、曲げモーメントゼロの条件は $\partial^2 \Phi / \partial X^2 = 0$ に帰着します（辺 $Y = 0, L_y$ でも対称）。まとめると4辺すべてで次が成り立ちます。

    $$
    \Phi = 0 \quad \text{かつ} \quad \nabla^2 \Phi = \frac{\partial^2 \Phi}{\partial X^2} + \frac{\partial^2 \Phi}{\partial Y^2} = 0
    $$

3. **4階方程式を2階方程式へ因数分解する：**
    $\nabla^4 \Phi = \beta^4 \Phi$ を次のように因数分解します。

    $$
    (\nabla^2 - \beta^2)(\nabla^2 + \beta^2)\Phi = 0
    $$

    $\psi = (\nabla^2 + \beta^2)\Phi$ と置きます。境界上では $\Phi = 0$ かつ $\nabla^2 \Phi = 0$ なので、そこでは $\psi = 0$ です。境界でゼロになる $(\nabla^2 - \beta^2)\psi = 0$ の解は $\psi \equiv 0$ しかありません（両辺に $\psi$ を掛けて部分積分すると $-\iint (\lvert\nabla\psi\rvert^2 + \beta^2 \psi^2)\,dA = 0$ となるため）。こうして4階の板の問題が、お馴染みの **2次元ヘルムホルツ方程式**（長方形のドラムの皮と同じ空間方程式）へ帰着します。

    $$
    \nabla^2 \Phi + \beta^2 \Phi = 0 \qquad (\text{境界上で } \Phi = 0)
    $$

4. **$X$ と $Y$ を分離し、座標を正規化する：**
    $\Phi(X, Y) = \phi_X(X)\,\phi_Y(Y)$ と置くと、方程式は2つの1次元振動子へ分離します。

    $$
    \phi_X'' + \beta_x^2 \phi_X = 0, \qquad \phi_Y'' + \beta_y^2 \phi_Y = 0 \qquad (\beta_x^2 + \beta_y^2 = \beta^2)
    $$

    両端（$0$ と $L_x$、あるいは $0$ と $L_y$）でゼロになる解は、$\beta_x = m\pi / L_x$、$\beta_y = n\pi / L_y$（$m, n \in \{1, 2, 3, \dots\}$）のサイン波だけです。無次元座標 $x = X / L_x \in [0, 1]$、$y = Y / L_y \in [0, 1]$ に切り替えると次が得られます。

    $$
    \Phi_{mn}(x, y) = \sin(m\pi x)\,\sin(n\pi y)
    $$

    そして $\omega_{mn} = \sqrt{D}\,\beta^2 = \sqrt{D}\,(\beta_x^2 + \beta_y^2)$ から、固有周波数も同時に出てきます。

    $$
    f_{mn} \propto \frac{m^2}{L_x^2} + \frac{n^2}{L_y^2} \propto m^2 + \frac{n^2}{\alpha^2} \qquad \left(\alpha = \frac{L_y}{L_x}\right)
    $$

!!! note "なぜ教科書では「単純支持」が標準なのか？"
    単純支持は、長方形板の固有モードが初等関数の積にきれいに分解できる事実上**唯一の**境界条件です。**固定端（clamped）**（平らに接着された端）や**自由端（free）**（空中に吊るされた端）では $(\nabla^2 + \beta^2)\Phi = 0$ に分離できなくなるため、初等関数による厳密解が存在せず、有限要素法（FEM）などの数値解法や近似が必要になります。

---

### 2. 膜（メンブレン）と板（プレート）：分散と一定のモード密度

**膜**（ドラムの皮）も**板**（シンバル・ゴング・鉄板）も薄い2次元平面であり、単純支持された長方形ではまったく同じモード形状 $\sin(m\pi x)\sin(n\pi y)$ を共有します。それでも音がまったく違うのは、**復元力**が異なるからです——1次元における**弦（張力）**と**木琴の音板（剛性）**の2次元版にあたります。

| 性質 | 膜（ドラムの皮） | 板（金属板・ゴング） |
|---|---|---|
| **復元力** | 端から引っ張る外部の**張力** | 内部の**曲げ剛性** |
| **支配 PDE** | $\dfrac{\partial^2 w}{\partial t^2} = c^2 \nabla^2 w$（2階） | $\dfrac{\partial^2 w}{\partial t^2} = -D \nabla^4 w$（4階） |
| **分散関係** | $\omega = c\,\beta$ | $\omega = \sqrt{D}\,\beta^2$ |
| **波の速さ** | 周波数によらず一定（**非分散**） | **高周波ほど速い**（**分散あり**） |
| **長方形の周波数比** | $f_{mn} \propto \sqrt{m^2 + n^2/\alpha^2}$ | $f_{mn} \propto m^2 + n^2/\alpha^2$ |
| **モード密度**（1 Hz あたりのモード数） | 周波数に比例して増える（$\propto f$） | 全帯域で**ほぼ一定** |
| **端の支持** | 張力をかけて固定する必要がある | 完全に自由な端でも振動できる |

#### なぜ2階と4階の違いが出るのか？

- **膜**は局所的な**曲率**（$\nabla^2 w$）に比例して引き戻します。
- **板**は曲率（$\nabla^2 w$）に比例する曲げモーメントで曲げに抵抗し、横方向の復元力はそのモーメントのさらに2階微分になるため、空間微分が**4階**（$\nabla^4 w$）になります。短い波長（大きい $\beta$）ほど鋭く曲がって格段に硬く感じるため、高周波の曲げ波ほど速く伝わります（$v_p = \omega / \beta = \sqrt{D}\,\beta \propto \sqrt{f}$）。この分散によって、鋭い衝撃の高周波成分が低周波成分を追い越し、明るくきらめく金属的なアタックに滲んでいくのです。

#### 高周波ほど広がるのに、なぜ板のモード密度は*一定*なのか？

2次元の板では、互いに逆向きの2つの効果が**ちょうど打ち消し合います**！$(m, n)$ モード空間における原点からの距離を $r = \sqrt{m^2 + n^2}$（波数 $\beta$ に比例）とします。

1. **分散が周波数軸を引き伸ばす（密度を下げる効果）：**
    $f \propto v \cdot r$ であり、板では $v \propto r$ なので $f \propto r^2$ です。微小幅 $dr$ を進むと周波数はより広い帯域 $df \propto r\,dr$ へ広がります。1次元（木琴の音板のようにモードが一直線 $m = 1, 2, 3, \dots$ に並ぶ場合）では、周波数が $1, 4, 9, 16, \dots$ と離れていき、高周波ほど**疎に**なります。

2. **2次元では $r$ が大きいほど多くの $(m, n)$ ペアが詰まる（密度を上げる効果）：**
    2次元では、半径 $r$・幅 $dr$ の細い円環の中に入る整数ペア $(m, n)$ の個数は円環の面積に比例します：$dN \propto r\,dr$。

両者を割って、1 Hz あたりのモード数（$dN / df$）を求めます。

- **膜**（$f \propto r \implies df \propto dr$）：

    $$
    \frac{dN}{df} \propto \frac{r\,dr}{dr} = r \propto f \qquad \text{（高周波ほどどんどん密になる）}
    $$

- **板**（$f \propto r^2 \implies df \propto r\,dr$）：

    $$
    \frac{dN}{df} \propto \frac{r\,dr}{r\,dr} = \text{一定} \qquad \text{（} r \text{ がきれいに約分される！）}
    $$

| 振動体 | 次元の効果（$dN$） | 速度・分散の効果（$df$） | モード密度（$dN / df$） |
|---|---|---|---|
| **弦（1次元）** | 一定（$dr$） | 一定（$dr$） | **一定**（整数倍音） |
| **棒（1次元）** | 一定（$dr$） | $r$ 倍に広がる（$r\,dr$） | **疎になる**（$\propto 1/\sqrt{f}$） |
| **膜（2次元）** | $r$ 倍に増える（$r\,dr$） | 一定（$dr$） | **密になる**（$\propto f$） |
| **板（2次元）** | $r$ 倍に増える（$r\,dr$） | $r$ 倍に広がる（$r\,dr$） | **打ち消し合って一定** |

低域から高域まで均一なモード密度——そして金属的な分散——こそが、EMT 140 のような古典的スタジオ用**プレートリバーブ**に、張った膜ではなく大きな鉄板が使われる理由でもあります。

!!! tip "現実の楽器はその中間にあります"
    現実の物体は張力と曲げ剛性の**両方**を持ち得ます：$\partial_{tt} w = c^2 \nabla^2 w - D \nabla^4 w$。太いピアノ弦は剛性のせいで高次倍音にわずかな非調和性を帯びますし、逆に薄いゴングやシンバルを強く叩くと面内に引き伸ばされ、一時的な**張力**（膜のような効果）が生じてピッチが曲がり、モード同士が結合します（[第3部](03-pitch-glide.md) と [第4部](04-shimmer-cascade.md) で扱います）。

---

### 3. モード分解：入力の射影と出力の合成

モード分解は、1つの2次元偏微分方程式を $M$ 個の完全に独立した1次元振動子へと変換します。

$$
w(x, y, t) = \sum_{j=1}^{M} q_j(t)\,\Phi_j(x, y)
$$

これを初めて見たとき、自然と次の3つの疑問が浮かびます。

#### 対称なサイン波だけで非対称な動きを表せるの？

個々の $\Phi_{mn}(x, y)$ はどれも中心 $(0.5, 0.5)$ まわりに整った対称形をしています。では、これらを足し合わせると板は対称にしか振動できないのでしょうか？

**いいえ。** **対称**（奇数 $m$）モードと**反対称**（偶数 $m$）モードを足し合わせることで、どんな非対称な形でも作れます。1次元でたった2つのモードだけでも次のようになります。

```text
  Mode 1 (symmetric)     :   +    +       ╭─────╮
  Mode 2 (antisymmetric) :   +    -       ╭─╮   ╰─╯
  ──────────────────────────────────────────────────
  Sum    (asymmetric!)   :  ++    0       ╭──╮_____
```

左半分では $(+) + (+) = \text{大きな山}$ になり、右半分では $(+) + (-) = \text{打ち消し合い}$ になります。十分な個数のモードを使えば（フーリエ級数の**完全性**）、境界でゼロになるどんな形——マレットで角の近くを叩いた直後の鋭いへこみであっても——同じ基底関数 $\Phi_{mn}$ の組み合わせで表現できます。

打撃位置 $(x_s, y_s)$ を変えると、振動はまったく別物になります。重み $e_{mn} = \Phi_{mn}(x_s, y_s)$ の**配合と符号**が変わるからです。

- ど真ん中 $(0.5, 0.5)$ を叩くと、偶数の $m$ または $n$ すべてで $e_{mn} = 0$ になり、対称モードだけが鳴ります。
- 中心より左を叩くと、対称モードと反対称モードが左側で同じ符号になるよう励振され、マレットが当たった場所に最初の押し込みが集中します。
- 中心より右を叩くと反対称モードの符号が反転し、代わりに右側へ最初の押し込みが集中します。

*（このモデルにおける実際の近似は、単純支持の境界条件と、無限和を可聴帯域の有限個のモード——第2部では 48 個——で打ち切っている点です。）*

#### なぜ空間微分が消えるのか

$w = \sum_j q_j(t)\,\Phi_j$ を代入すると、なぜ $\nabla^4$ が消えてしまうのでしょうか？サイン波を**2回微分**すると、元のサイン波に定数を掛けたものが戻ってくるからです（$\sin \to \cos \to -\sin$）。$\beta_x = m\pi / L_x$、$\beta_y = n\pi / L_y$ とすると：

$$
\frac{\partial^2 \Phi_{mn}}{\partial X^2} = -\beta_x^2\,\Phi_{mn}, \qquad
\frac{\partial^2 \Phi_{mn}}{\partial Y^2} = -\beta_y^2\,\Phi_{mn}
$$

足し合わせると $\nabla^2 \Phi_{mn} = -(\beta_x^2 + \beta_y^2)\,\Phi_{mn}$ になり、もう一度 $\nabla^2$ を適用すると同じ定数がもう一度前に出ます。

$$
D\,\nabla^4 \Phi_{mn} = D(\beta_x^2 + \beta_y^2)^2\,\Phi_{mn} = \omega_{mn}^2\,\Phi_{mn}
$$

$w = \sum_j q_j(t)\,\Phi_j$ を $\partial_{tt} w + D\nabla^4 w = F$ に代入すると：

- $\partial_{tt}$ は $q_j(t)$ だけに作用 $\implies \sum_j \ddot{q}_j\,\Phi_j$
- $D\nabla^4$ は $\Phi_j$ だけに作用 $\implies \sum_j q_j\,(\omega_j^2 \Phi_j)$

まとめると、**空間微分がどこにも残らなくなります**。

$$
\sum_{j=1}^{M} \bigl(\ddot{q}_j(t) + \omega_j^2 q_j(t)\bigr)\,\Phi_j(x, y) = F(x, y, t)
$$

これこそが固有関数を選ぶ本質的な理由です。厄介な微分演算子（$D\nabla^4$）が、単なる定数（$\omega_j^2$）の掛け算に変わってしまうのです。

#### 直交性を使って1つのモードだけを取り出す

いまの段階では、まだ $M$ 個のモードが1つの式の中に混ざっています。

$$
(\ddot{q}_1 + \omega_1^2 q_1)\Phi_1 + (\ddot{q}_2 + \omega_2^2 q_2)\Phi_2 + (\ddot{q}_3 + \omega_3^2 q_3)\Phi_3 + \cdots = F
$$

ここからモード2**だけ**を抜き出すにはどうすればよいでしょうか？普通の3次元ベクトルを思い出してください。$a\,\vec{e}_x + b\,\vec{e}_y + c\,\vec{e}_z = \vec{v}$ から $b$ だけを取り出したいときは、$\vec{e}_y$ との**内積**を取ります。直交する軸は消え（$\vec{e}_x \cdot \vec{e}_y = \vec{e}_z \cdot \vec{e}_y = 0$）、$\vec{e}_y \cdot \vec{e}_y = 1$ だけが残ります。

$[0, 1]^2$ 上の関数では、**「2つの関数を掛けて板全体で積分する」**ことがまさに内積にあたります。

- **異なるモード（$i \ne j$）：** $[0, 1]$ 上の $\sin(\pi x)\sin(2\pi x)$ を考えてみましょう。左半分は正、右半分はその完全な負の鏡像になっているため、面積の合計は **$0$** に打ち消し合います。
- **同じモード（$i = j$）：** $\sin^2(m\pi x) \ge 0$ はどこでも非負なので打ち消し合わず、1次元での面積は $1/2$、2次元では $\frac{1}{2} \times \frac{1}{2} = \frac{1}{4}$ になります。

$$
\iint_{[0,1]^2} \Phi_i(x, y)\,\Phi_j(x, y)\,dx\,dy = \begin{cases} 1/4 & (i = j) \\ 0 & (i \ne j) \end{cases}
$$

ここで先ほどの混合式の両辺に $\Phi_2(x, y)$ を掛けて $[0, 1]^2$ 上で積分します。$q_j(t)$ は時間だけの関数なので、空間積分の外へそのまま出せます。

$$
(\ddot{q}_1 + \omega_1^2 q_1)\underbrace{\iint \Phi_1 \Phi_2\,dA}_{=\,0}
+ (\ddot{q}_2 + \omega_2^2 q_2)\underbrace{\iint \Phi_2 \Phi_2\,dA}_{=\,1/4}
+ (\ddot{q}_3 + \omega_3^2 q_3)\underbrace{\iint \Phi_3 \Phi_2\,dA}_{=\,0} + \cdots
= \iint F\,\Phi_2\,dA
$$

$j = 2$ 以外のすべての項が消えました！共通係数 $1/4$ を外力のスケールに吸収すれば、完全に独立した $M$ 個の1次元振動子（減衰項 $2\sigma_i \dot{q}_i$ を追加）が残ります。

$$
\ddot{q}_i + 2\sigma_i \dot{q}_i + \omega_i^2 q_i = e_i\,f(t)
$$

#### 入力の射影と出力の合成（Projection In & Sum Out）

```text
               [Projection In]         [M independent oscillators]         [Sum Out]
             × e_i = Φ_i(x_s, y_s)                                    ╭── × o_{L,i} ──▶ Left
Mallet f(t) ───────────────────────▶  Mode i (ω_i, σ_i, q_i(t))  ────┤
                                                                      ╰── × o_{R,i} ──▶ Right
```

- **入力の射影（打撃重み）：** 1点 $(x_s, y_s)$ を叩くマレットは点荷重 $F(x, y, t) = f(t)\,\delta(x - x_s)\,\delta(y - y_s)$ として表せます。これを $\Phi_i$ に射影すると、単に打撃点におけるモード形状の値 $e_i = \Phi_i(x_s, y_s)$ になります。**節線**（$\Phi_i = 0$）の上を叩くと、そのモードは完全に無音になります。
- **出力の合成（ピックアップ重み）：** 2つのピックアップ点 $(x_L, y_L)$ と $(x_R, y_R)$ で聴くには、その座標を和に戻し、変位 $q_i$ ではなく**速度** $\dot{q}_i$ を足し合わせます（放射される音圧は板の位置ではなく、板が空気を押す速さに比例するため）。$o_{L,i} = \Phi_i(x_L, y_L)$ と $o_{R,i} = \Phi_i(x_R, y_R)$ はモードごとに大きさも符号（$\pm$ 位相）も異なるため、追加のエフェクトなしで豊かなステレオ音像が自動的に得られます。

---

### 4. 周波数依存の減衰：なぜ線形の $\sigma(f)$ がうまく機能するのか

[第2部](02-linear-plate.md) では、減衰率 $\sigma(f)$ を $0\text{ Hz}$ と $5\text{ kHz}$ の間で線形補間しました。

$$
\sigma(f) = \sigma_0 + (\sigma_{5\text{k}} - \sigma_0)\frac{f}{5000}
$$

直線で近似するのは物理的に妥当なのでしょうか？音響合成においては、次の3つの理由から**はい——標準的なモデルです**。

1. **標準的な減衰平板 PDE と厳密に一致する：**
    物理モデリング音響合成（Bilbao の *Numerical Sound Synthesis* など）では、周波数依存の損失は通常 $2\sigma_0 w_t - 2\sigma_1 \nabla^2 w_t$ と書かれます。モード分解のもとでは $-\nabla^2 \Phi_i = \beta_i^2 \Phi_i$ であり、板では $\beta_i^2 \propto f_i$ なので、各モードの減衰率は $\sigma(f_i) = \sigma_0 + \sigma_1 \beta_i^2 = \sigma_0 + c\,f_i$ となり、**厳密に $f$ の一次関数**になります。
2. **一定 $Q$ の構造減衰と一致する：**
    広い帯域にわたり、金属の内部摩擦は1振動周期ごとにほぼ一定割合 $\eta = 1/Q$ のエネルギーを失います。モードは1秒間に $f$ 回振動するため $\sigma = \pi \eta f$ が $f$ に比例し、そこに支持部や空気粘性による周波数非依存のベースライン $\sigma_0$ が加わります。
3. **$T_{60}$ ではなく $\sigma$ を補間すれば高周波で破綻しない：**
    もし $T_{60}(f)$ を直接直線で補間すると、$5\text{ kHz}$ を超えて外挿した先ですぐに $T_{60} \le 0$ になり、モードが発散してしまいます。$\sigma = \ln(1000)/T_{60}$ を補間すればあらゆる周波数で $\sigma(f) > 0$ が保たれ、$T_{60}(f)$ は滑らかにゼロへ近づいていきます（$0\text{ Hz}$ で $8.0\text{ s}$、$5\text{ kHz}$ で $1.5\text{ s}$、$10\text{ kHz}$ で約 $0.82\text{ s}$、$20\text{ kHz}$ で約 $0.43\text{ s}$）。

*（実際の金属板は完全な直線からはいくらか外れます：熱弾性減衰は板厚に依存するゼナー周波数付近でピークを持ち、空気放射損失は曲げ波の速度が空気中の音速を超えるコインシデンス周波数より上で急増し、さらに吊り方によるモードごとのばらつきもあります。シンセシスにおいては、線形な $\sigma(f)$ がわずか2つの直感的なパラメーターで高域シマーの自然な減衰を過不足なく捉えます。）*

---

### 5. `build_plate` のパラメーター

[`crates/dora-tutorial/examples/02_linear_plate.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-tutorial/examples/02_linear_plate.rs) では、振動板バンクを次のように構築しています。

```rust
let mut modes = build_plate(180.0, 1.37, 48, 8.0, 1.5, (0.37, 0.41));
```

| パラメーター | 例 | 意味 | 音への影響 |
|---|---|---|---|
| `f0` | `180.0` | 基本周波数 $f_{11}$（Hz） | 板全体のピッチ・サイズ。`norm = 1 + 1/alpha²` で割ることで、モード $(1, 1)$ が厳密に `f0` になる。 |
| `alpha` | `1.37` | アスペクト比 $\alpha = L_y / L_x$ | 倍音の間隔。`1.0`（正方形）では $(m, n)$ と $(n, m)$ が一致し、`1.37` では散らばって密な金属的部分音になる。 |
| `count` | `48` | モード数 $M$ | $(m, n) \in [1, 20]^2$ のうち `0.45 * SAMPLE_RATE` 未満の低い方から `count` 個を採用。増やすと高域が明るくなり、CPU 負荷は線形に増える。 |
| `decay_low_s` | `8.0` | $0\text{ Hz}$ における $T_{60}$（秒） | $\sigma_0 = \ln(1000) / \text{decay\_low\_s}$ に変換。低域の胴鳴りがどれだけ長く響くかを決める。 |
| `decay_5k_s` | `1.5` | $5\text{ kHz}$ における $T_{60}$（秒） | $\sigma_{5\text{k}} = \ln(1000) / \text{decay\_5k\_s}$ に変換し全周波数へ線形外挿。`decay_low_s` より短くすると高域が先に消える。 |
| `strike_pos` | `(0.37, 0.41)` | 正規化された打撃点 $(x_s, y_s) \in [0, 1]^2$ | $\Phi_{mn}(x_s, y_s)$ で各モードの `strike` 重みを計算。$(0.5, 0.5)$ のような節線を外すことで偶数・奇数モードの両方が鳴る。 |

*（ステレオ聴取点 `pickup_left = (0.23, 0.61)` と `pickup_right = (0.71, 0.33)` は `build_plate` 内に固定されており、同様に評価して `out_left` と `out_right` を設定しています。）*

---

### 参考サイト・動画・読み物（第2部）

#### 偏微分方程式・フーリエ級数・直交性
- **[3Blue1Brown — *But what is a partial differential equation?* (YouTube)](https://www.youtube.com/watch?v=ly4S0oi3Yz8)** — 偏微分方程式と、空間の曲率（2階微分）が波や熱の動きを生む直感を視覚的に解説（英語）。
- **[3Blue1Brown — *But what is a Fourier series? From heat flow to drawing with circles* (YouTube)](https://www.youtube.com/watch?v=r6sGWTCMz2k)** — 任意の形状が直交性によって独立なサイン波へ分解される仕組みを解説（英語）。

#### 振動板・膜・モーダルシンセシス
- **[Wikipedia — Vibration of plates](https://en.wikipedia.org/wiki/Vibration_of_plates)** & **[Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory)** — 重調和平板方程式と境界条件（単純支持・固定・自由）の導出リファレンス（英語）。
- **[Wikipedia — Vibrations of a circular membrane](https://en.wikipedia.org/wiki/Vibrations_of_a_circular_membrane)** & **[Chladni figures](https://en.wikipedia.org/wiki/Chladni_figures)**（日本語版：[クラドニ図形](https://ja.wikipedia.org/wiki/%E3%82%AF%E3%83%A9%E3%83%89%E3%83%8B%E5%9B%B3%E5%BD%A2)）— 膜や金属板の2次元節線の視覚的な比較。
- **[Julius O. Smith III — *Physical Audio Signal Processing* (CCRMA, Stanford)](https://ccrma.stanford.edu/~jos/pasp/)** — モード表現、並列レゾネーターバンク、分散のある板や棒の音響合成を網羅（英語）。

---

準備はできましたか？ **[第1部 — バネにつながれた1つの質点](01-mass-spring.md)** または **[第2部 — 1つの振動子から振動板へ](02-linear-plate.md)** へ進みましょう。
