# 第6部: 楽器の完成

ここまでで、`dora` を構成する物理要素はすべて揃いました。厳密にチューニングされた線形振動子、2次元板の固有モード、マレットの接触パルス、張力による伸び、$O(M)$ のシマー結合、そしてドームの曲率です。

プロトタイプを [`crates/dora-core`](https://github.com/yutannihilation/dora/tree/main/crates/dora-core) の本番 `no_std` エンジンへ仕上げるために、あと3つのエンジニアリング要素が残っています。

1. **聴覚に基づく ERB モード間引き**：64〜96 個のモードで 14 kHz までの可聴帯域全体をカバーするため。
2. **日本の梵鐘（除夜の鐘）**：まったく同じ線形エンジンに、わずかにデチューンしたモードペアを組み合わせて実現する。
3. **3つの `f32` 数値安全策**：極端な設定でも単精度浮動小数点がドリフトしたり桁落ちしたりしないようにするため。

## 1. ERB スケールによる聴覚的モード選択

62 Hz の長方形板には、14 kHz 未満に **353 個のモード**が存在します。単純に低い方から 96 個だけを選ぶと、最高モードは 4 kHz 付近で止まってしまい、ゴングが暗くこもった音になってしまいます。

人間の聴覚は、**等価矩形帯域幅（ERB: Equivalent Rectangular Bandwidth）**の数分の1より近接した個別の部分音を分離して聴き分けることができません。

$$
\text{ERB}(f) = 21.4\,\log_{10}(1 + 0.00437\,f)
$$

`crates/dora-core/src/modes.rs` の `plate_select` は次のように動作します。

1. モード予算の**下位 1/4** は間引かずにすべて保持します（耳が個々の部分音をはっきり聴き分けられる低域）。
2. 残りのモードは ERB スケール上で等間隔になるように間引き、二分探索（`plate_density`）を使って、予算ちょうどのモード数で `min(14 kHz, 0.45 · sr)` まで綺麗に届く密度を求めます。

## 2. 日本の梵鐘（除夜の鐘）

肉厚な青銅の梵鐘は叩いてもほとんど伸びないため、その物理は**完全に線形**（$\tau = \gamma = \chi = 0$）です。あの象徴的な響きを生むのは、次の3つの線形な特徴です。

- **非調和な部分音列**：実測された梵鐘の部分音比はおよそ `2 : 5 : 7 : 9 : 11 : 13 : 16`（基本音に対して `1.0, 2.5, 3.5, 4.5, 5.5, 6.5, 8.0`）に従います。
- **うなり（beating pairs）**：真円な鐘ではすべてのモードが縮退したペア（$\cos m\theta$ と $\sin m\theta$）になっています。鋳造時のわずかな非対称性や撞座（つきざ）の存在によって各ペアが 1% 未満だけ分裂し、ゆったりと催眠的な振幅のうなりを生みます。
- **出力チルト（`tone`）**：モード速度 $\Delta_i$ をそのまま読み取ると高周波が強調されます（$\propto \omega_i$）。各モードの出力に $(\omega_0 / \omega_i)^{\text{tone}}$ を掛けることで、明るい速度出力（`tone = 0`）から重厚な変位出力（`tone = 1`）まで滑らかに変化させられます。

## 3. `dora-core` における3つの `f32` 安全策

第3部の離散エネルギーの証明は**厳密な実数演算**を仮定していました。32-bit の `f32` で極端なストレステスト設定（通常シマーの 750 倍）を走らせると、3つの繊細な浮動小数点の問題が顔を出します。`crates/dora-core/src/engine.rs` はこれら3つすべてを対策しています。

1. **$G = g^\top D^{-1} g$ に対する条件数リミット（`CONDITION_LIMIT = 1e5`）**：
   $G$ が非常に大きくなると、`p[i] - c * g[i] * damp[i]` でほぼ等しい2つの `f32` 値を引き算することになり、有効数字が失われます。$G > 10^5$ のとき、`engine.rs` はそのサンプルだけ `g` を $\sqrt{10^5 / G}$ 倍に縮小します。エネルギー恒等式は*任意の*ベクトル `g` に対して成り立つため、安定性が損なわれることはありません。
2. **倍精度（`f64`）による内積のアキュムレータ**：
   `g_dot_g`、`g_dot_p`、`work` の3つの総和を `f64` で累積することで、丸め誤差によってエネルギーが 1 サンプルあたり $10^{-5}$ ずつドリフトするのを防ぎます。
3. **$\psi$ を直接計算値へと引き戻す補正**：
   $\varphi(q)$ は二次形式なので、$\psi^{n+\frac{1}{2}}$ は $q^{n+1}$ と $q^n$ から直接求めることもできます。

   ```rust
   let advanced = (self.psi as f64 + scale * work) as f32;
   let direct = tension + next_u * v + next_v * u + self.dome * (self.q[0] + before);
   let bound = advanced.abs();
   self.psi = if bound.is_finite() { direct.clamp(-bound, bound) } else { 0.0 };
   ```

   `direct` を `[-|advanced|, +|advanced|]` の範囲にクランプすることで、**$\psi^2$（離散エネルギーのうち $\psi$ が担う分）を決して増やすことなく**、$\psi$ を厳密な拘束多様体の上へ引き戻します。これがないと、蓄積した丸め誤差で $\psi$ が逆符号に張り付き、板が曲がったまま元に戻らなくなる恐れがあります！

## 4. チュートリアルと `dora-core` の対応表

これで [`crates/dora-core/src/engine.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-core/src/engine.rs) を開けば、すべての関数が何をしているか一目で分かるはずです。

| チュートリアルの内容 | `dora-core` での実装箇所 |
|---|---|
| 第1部: 速度形式の振動子と離散エネルギー | `Gong::step_linear`, `Gong::energy_f64` (`engine.rs`) |
| 第2部: 板モード、打撃パルス、ステレオピックアップ | `modes::build`, `Gong::next_force` (`modes.rs`, `engine.rs`) |
| 第3〜5部: 張力、シマー、ドーム、Sherman–Morrison | `Gong::step_coupled`, `Gong::configure` (`engine.rs`) |
| 第6部: ERB 間引きと梵鐘のペアモード | `plate_density`, `plate_select`, `Shape::TempleBell` (`modes.rs`) |
| 第6部: `f32` 安全策とパラメーター変更時のエネルギー上限 | `CONDITION_LIMIT`, `direct.clamp(-bound, bound)`, `Gong::limit_energy` (`engine.rs`) |

## 5. コードを実行する

[`crates/dora-tutorial/examples/06_full_gong.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-tutorial/examples/06_full_gong.rs) を実行します。

```bash
cargo run --release -p dora-tutorial --example 06_full_gong
```

出力は次のとおりです。

```text
Wrote out/tutorial/06_temple_bell.wav (from-scratch 14-mode beating temple bell)
dora-core tam-tam: 96 ERB-selected modes spanning 62.0 Hz .. 13707.0 Hz
Final discrete energy after 8 s: 1.516e-9
Wrote out/tutorial/06_tam_tam.wav (full dora-core tam-tam)
```

## 次のステップ

- `cargo run --release -p dora-play` を実行し、すべてのパラメーターをリアルタイムでいじりながら鳴らしてみましょう（**Space** キーで打撃）。
- [theory.html](../theory.html) で計測結果、スペクトログラム、各種音声サンプルの比較を確認できます。
- 自分なりの拡張もぜひ試してみてください：円形膜のモードテーブル（ベッセル関数の零点）、独立した2つ目の非線形スカラー $\psi_2$、あるいは非線形なマレット接触モデルなど！
