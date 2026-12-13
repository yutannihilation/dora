# 第3部: 非線形性とピッチグライド

平らな京劇ゴングを強く叩くと、最初のピッチが目立って**高く（シャープに）**なり、振動が減衰するにつれて下方向へグライドします。

なぜでしょうか？薄い金属板は、板厚と同じくらい大きくたわむからです。端が拘束された板を大きく曲げると、金属を**引き伸ばす（stretching）**ことにもなります——ギターの弦を大きく引っ張るとピッチが上がるのとまったく同じ原理です。

難しいのは非線形な力を数式で書くことではなく、それを**発散させずに時間発展させる**ことです。この章では、`dora-core` で使われている厳密なエネルギー保存スキームを導出し、最初の下降ピッチグライドを聴いてみます。

## 1. たった1つのスカラー $\psi$ による非線形ポテンシャルエネルギー

フェップル・フォン・カルマン（Föppl–von Kármán）の平板方程式では、面内の伸びによって4次のポテンシャルエネルギー $V'(q)$ が加わります。何百もの $O(M^2)$ 応力テンソルを毎回計算する代わりに、1つのスカラー**二次形式** $\varphi(q)$ を定義して次のように置きます。

$$
V'(q) = \frac{1}{2}\,\psi^2, \qquad \psi = s\,\varphi(q)
$$

純粋な板の伸び（Berger の近似）では、$\varphi(q)$ は板全体の平均二乗勾配を表します。

$$
\varphi(q) = \tau \sum_{m=1}^{M} \lambda_m q_m^2
$$

ここで $\tau$ は**張力（tension）**のコントロール、$\lambda_m = \omega_m / \omega_0$ です。

$V'(q) = \frac{1}{2}\psi^2$ がモード $m$ に及ぼす力は、連鎖律から次のように求まります。

$$
-\frac{\partial V'}{\partial q_m} = -\psi \cdot \frac{\partial \psi}{\partial q_m} = -\psi\, g_m, \qquad g = \nabla \psi
$$

張力項では $g_m \propto \tau \lambda_m q_m$ なので、力は $-\psi\, g_m \propto -\tau^2 \!\left(\sum_j \lambda_j q_j^2\right)\!\lambda_m q_m$ となります。これは、全体の振動振幅が大きいほど硬くなる**追加のバネ**です！強い打撃 $\Rightarrow$ 硬いバネ $\Rightarrow$ 高いピッチ $\Rightarrow$ 減衰するにつれてピッチが下降する、という仕組みです。

## 2. 発散せずに時間発展させる：エネルギー二次化

もし $-\psi(q^n)\,g(q^n)$ をそのまま陽的なリープフロッグ更新に放り込むと、強い打撃で偽のエネルギーが注入され、数ミリ秒で `NaN` へ爆発してしまいます。

鍵となるアイデア（Bilbao ら、DAFx 2023）は、$\psi$ を半整数ステップ $\psi^{n-\frac{1}{2}}$ 上に生きる**独立した状態変数**として扱い、モードと対称に結合することです。

$$
q^{n+1} - 2q^n + q^{n-1} = -\kappa q^n - \sigma k\,(q^{n+1} - q^{n-1}) - (\psi^{n+\frac{1}{2}} + \psi^{n-\frac{1}{2}})\, g^n + e f^n
$$

$$
\psi^{n+\frac{1}{2}} = \psi^{n-\frac{1}{2}} + g^n \cdot (q^{n+1} - q^{n-1})
$$

第1式に $\Delta^n = q^{n+1} - q^{n-1}$ を掛けて全モード $m$ にわたって足し合わせると、何が起きるか見てみましょう。

$$
(\psi^{n+\frac{1}{2}} + \psi^{n-\frac{1}{2}})\, \underbrace{g^n \cdot \Delta^n}_{\psi^{n+\frac{1}{2}} - \psi^{n-\frac{1}{2}}} = (\psi^{n+\frac{1}{2}})^2 - (\psi^{n-\frac{1}{2}})^2
$$

**恒等的に望遠鏡和になって打ち消し合います！** 全体の離散エネルギーは次のようになります。

$$
E^{n+\frac{1}{2}} = |q^{n+1} - q^n|^2 + \sum_{m} \kappa_m q_m^{n+1} q_m^n + (\psi^{n+\frac{1}{2}})^2 \ge 0
$$

そして打撃パルスが終わった後（$f^n = 0$）は常に次が成り立ちます。

$$
E^{n+\frac{1}{2}} - E^{n-\frac{1}{2}} = -\sum_m \sigma_m k\,(\Delta_m^n)^2 \le 0
$$

**どのようなベクトル $g^n$、どのような張力 $\tau$ を選んでも、このシステムは決してエネルギーを増やしません。**

## 3. $O(M)$ 時間で陰的に解く（Sherman–Morrison）

ちょっと待ってください。$\psi^{n+\frac{1}{2}}$ は $\Delta^n = q^{n+1} - q^{n-1}$ に依存するので、未知数 $\Delta^n$ が両辺に現れています！$\psi^{n+\frac{1}{2}} = \psi^{n-\frac{1}{2}} + g \cdot \Delta$ をモード方程式に代入しましょう（$D = \operatorname{diag}(1 + \sigma_m k)$、$r_m = -\kappa_m q_m + 2d_m + e_m f$ と置きます）。

$$
D\,\Delta + (g \cdot \Delta)\, g = r - 2\psi\, g
$$

$$
\underbrace{(D + g g^\top)}_{\text{対角行列 + ランク1}} \Delta = r - 2\psi\, g
$$

対角行列にランク1の外積を足した行列には、**厳密な閉形式の逆行列**が存在します（Sherman–Morrison の公式）！第2部の通常の非結合ステップを $p = D^{-1} r$ とします。$(D + g g^\top)^{-1}$ を $r - 2\psi g$ に掛けると、次が得られます。

$$
\Delta = p - c\, D^{-1} g, \qquad c = \frac{2\psi + g \cdot p}{1 + g \cdot D^{-1} g}
$$

これだけです！逆行列計算もニュートン反復も不要で、モードに対する**単純な2回のループ**だけで解けます。

```rust
// パス1（予測）: 非結合ステップ p と勾配 g = ∇ψ を計算する
let (mut g_dot_g, mut g_dot_p) = (0.0f64, 0.0f64);
for i in 0..n {
    let q = self.q[i];
    let g = self.stretch[i] * q;
    let p = (-self.kappa[i] * q + 2.0 * self.d[i] + force * self.strike[i]) * self.damp[i];
    self.g[i] = g;
    self.p[i] = p;
    g_dot_g += (g as f64) * (g as f64) * (self.damp[i] as f64);
    g_dot_p += (g as f64) * (p as f64);
}

// たった1つのスカラー結合係数:
let c = ((2.0 * self.psi as f64 + g_dot_p) / (1.0 + g_dot_g)) as f32;

// パス2（補正）: 各モードから c · D⁻¹ g を引き、ψ を更新する
let mut work = 0.0f64;
for i in 0..n {
    let delta = self.p[i] - c * self.g[i] * self.damp[i];
    let next_d = delta - self.d[i];
    self.q[i] += next_d;
    self.d[i] = next_d;
    work += (self.g[i] as f64) * (delta as f64);
}
self.psi = (self.psi as f64 + work) as f32;
```

## 4. コードを実行する

[`crates/dora-tutorial/examples/03_pitch_glide.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-tutorial/examples/03_pitch_glide.rs) を実行します。

```bash
cargo run --release -p dora-tutorial --example 03_pitch_glide
```

出力は次のとおりです。

```text
Tension plate (f0 = 330 Hz, tension = 2, velocity = 1.6):
  t = 0.05 s -> mode 0 ≈  524.9 Hz ( +803 cents)
  t = 0.25 s -> mode 0 ≈  432.8 Hz ( +470 cents)
  t = 0.75 s -> mode 0 ≈  344.1 Hz (  +72 cents)
  t = 1.50 s -> mode 0 ≈  330.5 Hz (   +2 cents)
  t = 3.00 s -> mode 0 ≈  330.0 Hz (   +0 cents)
Max post-strike energy rise in any sample: 0.000e0
Wrote out/tutorial/03_pitch_glide.wav
```

`03_pitch_glide.wav` を聴いてみてください。ピッチが劇的に下方向へ滑り降りて 330 Hz に収束し、打撃後のどのサンプルでもエネルギーの最大増加量は文字どおり **`0.000e0`** です！

## 試してみよう

- `tension` を `50.0`、`velocity` を `10.0` まで極端に上げてみてください。そんな非常識な設定でも `Max post-strike energy rise` はゼロのままで、エンジンは決して発散しません。
- まだ何が足りないかにも注目してください。柔らかい 4 ms のマレットで叩くと、高域のシマーは一切現れません。$g_m = \text{stretch}_m \cdot q_m$ は $q_m = 0$ のときゼロになるため、最初から励振されていない高域モードは張力項だけでは決して目覚めないのです。

それを解決するのが **[第4部 — モード結合とシマー](04-shimmer-cascade.md)** です。
