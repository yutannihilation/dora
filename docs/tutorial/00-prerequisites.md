# Prerequisites & Math Primer

This page is a gentle, beginner-friendly reference for the physics and math behind the tutorial chapters. You do not need to memorize everything here before starting — feel free to skim it first, or jump back here whenever a symbol or step feels unfamiliar.

---

## Part 1: A Single Mass on a Spring

Before reading [Part 1](01-mass-spring.md), here are the notation conventions and four core ideas that make the equations click.

### Notation Cheat Sheet

A few symbols in physical-modeling audio look unusual if you are coming from introductory physics or general programming:

| Symbol | Meaning in this tutorial | Watch out for |
|---|---|---|
| $q(t)$ | Displacement from rest at time $t$ | Think of $q$ as "position". |
| $\dot{q},\; \ddot{q}$ | Velocity ($\frac{dq}{dt}$) and acceleration ($\frac{d^2 q}{dt^2}$) | Dots above a variable mean **time derivatives** (Newton's notation). |
| $f$ | Frequency in Hz (cycles per second) | **Not** the same as $f(t)$! |
| $f(t)$ | External driving force at time $t$ | Has $(t)$ attached (or $f^n$ in discrete time). Think of a mallet strike. |
| $\omega$ | Angular frequency, $\omega = 2\pi f$ (rad/s) | $2\pi$ radians = 1 full cycle. |
| $k$ | **Sample period**, $k = 1/f_s$ (seconds) | **Not** a spring constant! See the note below. |
| $q^n$ | Displacement at sample $n$, i.e. $q(nk)$ | The superscript $n$ is a **time-step index**, not a power ($q$ to the $n$-th). |
| $\kappa$ | Discrete spring stiffness coefficient | Greek letter *kappa* — replaces the spring stiffness so $k$ can mean time step. |

!!! note "Why is $k$ a time step instead of a spring constant?"
    In introductory physics, $k$ usually means spring stiffness and $\Delta t$ means time step. In finite-difference audio synthesis (following Stefan Bilbao's *Numerical Sound Synthesis*), it is standard convention to write **$k = 1/f_s$** for the time step in seconds (so $nk$ is time $t = n \cdot \Delta t$) and use **$\omega^2$** or **$\kappa$** for stiffness.

---

### 1. Newton's Second Law & Why Mass Disappears

Newton's second law says $ma = F_{\text{total}}$. For a mass $m$ attached to a spring (stiffness $K$) and a damper (damping coefficient $c$, like air resistance) pushed by an external force $F_{\text{ext}}(t)$:

$$
m\ddot{q}(t) = \underbrace{-K\,q(t)}_{\text{spring restoring force}} \underbrace{-\; c\,\dot{q}(t)}_{\text{damping force}} + \underbrace{F_{\text{ext}}(t)}_{\text{external force}}
$$

- The spring pulls **opposite** to displacement ($-Kq$).
- The damper pushes **opposite** to velocity ($-c\dot{q}$), gradually slowing the vibration down.
- $F_{\text{ext}}(t)$ is any force applied from outside — such as a mallet hitting a gong. It can be a single one-sample impulse, a smooth contact pulse lasting a few milliseconds, or repeated strikes while the instrument is still ringing.

Move all $q$ terms to the left-hand side:

$$
m\ddot{q}(t) + c\,\dot{q}(t) + K\,q(t) = F_{\text{ext}}(t)
$$

Now **divide both sides by $m$** (equivalently, normalize the mass to $m = 1$):

$$
\ddot{q}(t) + \underbrace{\frac{c}{m}}_{2\sigma}\dot{q}(t) + \underbrace{\frac{K}{m}}_{\omega^2}q(t) = \underbrace{\frac{F_{\text{ext}}(t)}{m}}_{f(t)}
$$

That gives the normalized equation in Part 1:

$$
\ddot{q}(t) + 2\sigma \dot{q}(t) + \omega^2 q(t) = f(t)
$$

In sound synthesis, pitch ($\omega$) and decay rate ($\sigma$) completely describe how a mode rings, so fixing $m = 1$ eliminates an unnecessary parameter.

#### What is $T_{60}$?

In acoustics, decay is measured by **$T_{60}$**: the time in seconds for the sound level to drop by **60 dB**.

- Every **$-20\text{ dB}$** divides amplitude by $10$, so **$-60\text{ dB}$** divides amplitude by $10^3 = 1000$.
- Energy is proportional to amplitude squared, so $-60\text{ dB}$ divides energy by $1000^2 = 10^6$ (one millionth).
- Because a damped oscillator's amplitude decays as $e^{-\sigma t}$, setting $e^{-\sigma T_{60}} = 1/1000$ gives $\sigma = \ln(1000) / T_{60} \approx 6.9078 / T_{60}$.

---

### 2. Discretizing Time & Centered Finite Differences

A computer cannot evaluate continuous time $t$. Instead, it computes samples spaced by one sample period $k = 1/f_s$ (at $f_s = 48{,}000\text{ Hz}$, $k \approx 20.8\text{ }\mu\text{s}$), giving values $\dots, q^{n-1}, q^n, q^{n+1}, \dots$ at times $t = nk$.

To approximate derivatives from discrete samples, we use **finite differences**:

- **Forward difference**: $\dfrac{q^{n+1} - q^n}{k}$ (uses present and 1 step ahead)
- **Backward difference**: $\dfrac{q^n - q^{n-1}}{k}$ (uses 1 step behind and present)
- **Centered difference**: $\dfrac{q^{n+1} - q^{n-1}}{2k}$ (symmetric around sample $n$)

#### Why the second derivative uses half-steps

Acceleration $\ddot{q}$ is the rate of change of velocity. Look at where the simplest velocity estimates live on the timeline:

```text
position q :    n-1             n             n+1
                 ●──────────────●──────────────●
velocity v :           n-1/2          n+1/2
                         ▲──────────────▲
accel.   a :                    n
                                ★
```

- The slope between $q^n$ and $q^{n+1}$ is centered halfway between them, at **$n + \frac{1}{2}$**:
  $v^{n+\frac{1}{2}} \approx \dfrac{q^{n+1} - q^n}{k}$
- The slope between $q^{n-1}$ and $q^n$ is centered at **$n - \frac{1}{2}$**:
  $v^{n-\frac{1}{2}} \approx \dfrac{q^n - q^{n-1}}{k}$
- Taking the difference of those two velocities (spaced by $k$ seconds) lands right back on integer step **$n$**:

$$
\ddot{q}(nk) \approx \frac{v^{n+\frac{1}{2}} - v^{n-\frac{1}{2}}}{k}
= \frac{q^{n+1} - 2q^n + q^{n-1}}{k^2}
$$

The numerator $q^{n+1} - 2q^n + q^{n-1} = (q^{n+1} - q^n) - (q^n - q^{n-1})$ is called the **second difference** (a difference of differences). Notice the units check out too: position $[\text{m}]$ divided by $k^2$ $[\text{s}^2]$ gives acceleration $[\text{m/s}^2]$.

!!! tip "Why not take the difference of velocities at $n+1$ and $n-1$?"
    Applying the full-step centered velocity twice gives $(q^{n+2} - 2q^n + q^{n-2}) / (4k^2)$. That has three drawbacks: it needs two steps ahead ($q^{n+2}$), its step size is doubled (4× larger error), and even and odd samples decouple from each other completely. Half-steps keep everything compact within the 3 nearest samples $q^{n-1}, q^n, q^{n+1}$.

#### Why centered differences are more accurate (Taylor series)

Expanding $q(t \pm k)$ around $t = nk$:

$$
\begin{aligned}
q^{n+1} &= q^n + k\dot{q}^n + \frac{k^2}{2}\ddot{q}^n + \frac{k^3}{6}\dddot{q}^n + \cdots \\
q^{n-1} &= q^n - k\dot{q}^n + \frac{k^2}{2}\ddot{q}^n - \frac{k^3}{6}\dddot{q}^n + \cdots
\end{aligned}
$$

- **Subtract** the two equations: even terms cancel $\implies \dot{q}^n = \dfrac{q^{n+1} - q^{n-1}}{2k} + O(k^2)$.
- **Add** the two equations: odd terms cancel $\implies \ddot{q}^n = \dfrac{q^{n+1} - 2q^n + q^{n-1}}{k^2} + O(k^2)$.

Because of symmetry, the first-order error cancels out automatically: halving $k$ cuts the error by $4\times$ instead of $2\times$.

---

### 3. Euler's Formula, Complex Sinusoids & Nyquist Frequency

In Part 1, to find the exact coefficient $\kappa$ that makes the discrete oscillator ring at exact frequency $f$, we plug $q^n = e^{i\omega k n}$ into the undamped equation. Why use an imaginary exponential instead of $\cos(\omega k n)$?

#### Euler's formula

$$
e^{i\theta} = \cos\theta + i\sin\theta
$$

Geometrically, multiplying by $e^{i\theta}$ simply **rotates** a point around the unit circle by angle $\theta$. Its real part is a cosine wave and its imaginary part is a sine wave.

Two consequences make discrete-time math effortless:

1. **Shifting in time becomes simple multiplication:**
    $q^{n+1} = e^{i\omega k (n+1)} = e^{i\omega k} \cdot e^{i\omega k n}$, so the common factor $e^{i\omega k n}$ divides right out of the equation.

2. **Adding opposite rotations recovers cosine:**
    Since $e^{-i\theta} = \cos\theta - i\sin\theta$, the imaginary parts cancel when you add them:

    $$
    e^{i\theta} + e^{-i\theta} = 2\cos\theta
    $$

Combining that with the half-angle identity $1 - \cos\theta = 2\sin^2(\theta/2)$ turns $2 - 2\cos(\omega k)$ into $\kappa = 4\sin^2(\omega k / 2)$. (Writing it with $\sin^2$ also avoids floating-point cancellation when $\omega k$ is tiny and $\cos(\omega k) \approx 1$.)

#### Nyquist frequency ($f_s / 2$)

In digital audio at sample rate $f_s$, the highest frequency that can be represented unambiguously is the **Nyquist frequency** $f_s / 2$ (two samples per wave cycle — e.g., $24\text{ kHz}$ at $f_s = 48\text{ kHz}$).

For any representable frequency $0 < f < f_s / 2$, the angle $\frac{\pi f}{f_s}$ lies strictly between $0$ and $\frac{\pi}{2}$ (90°), so $0 < \sin^2\!\left(\frac{\pi f}{f_s}\right) < 1$ and therefore **$0 < \kappa < 4$** is guaranteed automatically.

---

### 4. Mechanical Energy & Discrete Energy

In continuous physics, the total mechanical energy of a mass ($m = 1$) on a spring is kinetic energy plus potential energy:

$$
E(t) = \underbrace{\frac{1}{2}\dot{q}^2}_{\text{kinetic}} + \underbrace{\frac{1}{2}\omega^2 q^2}_{\text{potential}}
$$

Without damping or external force, $E(t)$ stays constant forever; with damping, it only decreases.

In a computer simulation, poorly chosen numerical methods (such as forward Euler) can accidentally **inject phantom energy** on every sample until the audio explodes to infinity. To prove our scheme can never blow up, we define a matching **discrete energy**:

$$
E^{n+\frac{1}{2}} = \underbrace{(q^{n+1} - q^n)^2}_{\text{kinetic } \propto\, (k\dot{q})^2} + \underbrace{\kappa\, q^{n+1} q^n}_{\text{potential } \propto\, (\omega k)^2 q^2}
$$

It has the half-integer index $n + \frac{1}{2}$ because the velocity term $q^{n+1} - q^n$ lives halfway between sample $n$ and sample $n+1$.

Two properties together form a **mathematical guarantee against explosion**:

1. **Always non-negative when $0 < \kappa < 4$:**
    Even though $q^{n+1} q^n$ can be negative when $q$ crosses zero, the expression can be rewritten as a sum of two squares:

    $$
    E^{n+\frac{1}{2}} = \left(1 - \frac{\kappa}{4}\right)(q^{n+1} - q^n)^2 + \frac{\kappa}{4}(q^{n+1} + q^n)^2 \ge 0
    $$

    Because both coefficients are positive for $0 < \kappa < 4$, $E$ can never drop below zero.

2. **Changes only by damping loss and external work:**
    With external force $f^n$ included, one step changes energy by:

    $$
    E^{n+\frac{1}{2}} - E^{n-\frac{1}{2}} = \underbrace{-\sigma k\,(\Delta^n)^2}_{\text{damping loss } \le 0} + \underbrace{f^n \Delta^n}_{\text{work done by force}}
    $$

    - While a mallet is pushing ($f^n \ne 0$), it injects energy (work = force × displacement). You can even strike again while the oscillator is still ringing using the exact same update equation.
    - The instant the force stops ($f^n = 0$), energy can **only decrease** (or stay constant if $\sigma = 0$). Since $E \ge 0$ and cannot grow, $q$ is mathematically trapped inside a finite bound and can never blow up.

---

### Helpful Websites, Videos & Further Reading

#### Harmonic Oscillators & Differential Equations
- **[3Blue1Brown — *Differential equations, a tourist's guide* (YouTube)](https://www.youtube.com/watch?v=p_di4Zn4wz4)** — Visual, intuition-first introduction to second-order ODEs (pendulums, springs, and phase space); companion notes at [3blue1brown.com](https://www.3blue1brown.com/topics/differential-equations).
- **[Steve Brunton — *Example Second-Order ODE: Spring-Mass-Damper* (YouTube)](https://www.youtube.com/watch?v=r1eWerqrcqo)** — Clear blackboard derivation of the damped mass-spring equation from $F = ma$.
- **[Paul's Online Math Notes — Mechanical Vibrations](https://tutorial.math.lamar.edu/Classes/DE/Vibrations.aspx)** — Step-by-step text walkthrough of undamped, damped, and forced mass-spring systems with worked examples.
- **[Wikipedia — Harmonic oscillator](https://en.wikipedia.org/wiki/Harmonic_oscillator)** — Handy reference for undamped, damped, and driven oscillators and their standard notation.

#### Finite Differences & Numerical Methods
- **[Steve Brunton — *Numerical Differentiation with Finite Difference Derivatives* (YouTube)](https://www.youtube.com/watch?v=9fGaTU1-f-0)** — Visual explanation of forward, backward, and centered differences and why centered differences are $O(k^2)$ accurate.
- **[Steve Brunton — *Numerical Differentiation: Second Derivatives and Differentiating Data* (YouTube)](https://www.youtube.com/watch?v=dKyqCPjhv0I)** — Follow-up covering the second difference $(q^{n+1} - 2q^n + q^{n-1}) / k^2$.
- **[Python Numerical Methods (UC Berkeley) — Finite Difference Approximating Derivatives](https://pythonnumericalmethods.studentorg.berkeley.edu/notebooks/chapter20.02-Finite-Difference-Approximating-Derivatives.html)** — Beginner-friendly text and Taylor-series error analysis.
- **[Wikipedia — Finite difference](https://en.wikipedia.org/wiki/Finite_difference)** — Quick reference table for first- and higher-order difference formulas.

#### Euler's Formula, Sinusoids & Digital Audio Basics
- **[3Blue1Brown — *The Physics of Euler's Formula* (YouTube)](https://www.youtube.com/watch?v=-j8PzkZ70Lg)** — Connects $e^{i\omega t}$ directly to a mass on a spring, showing why complex exponentials are the natural language of oscillation.
- **[BetterExplained — Intuitive Understanding of Euler's Formula](https://betterexplained.com/articles/intuitive-understanding-of-eulers-formula/)** — One of the clearest written visual explanations of why $e^{i\theta} = \cos\theta + i\sin\theta$ traces a circle.
- **[Julius O. Smith III — Euler's Formula (*Mathematics of the DFT*)](https://ccrma.stanford.edu/~jos/mdft/Euler_s_Formula.html)** — Concise audio-DSP perspective on Euler's formula and complex sinusoids.
- **[Monty Montgomery (Xiph.org) — *Digital Show & Tell* (YouTube)](https://www.youtube.com/watch?v=cIQ9IXSUzuM)** — Classic live-equipment demonstration of digital sampling and the Nyquist frequency ($f_s / 2$).
- **[Wikipedia — Nyquist frequency](https://en.wikipedia.org/wiki/Nyquist_frequency)** & **[Reverberation ($RT_{60}$)](https://en.wikipedia.org/wiki/Reverberation#RT60)** — Quick references for the $f_s / 2$ limit and 60 dB decay time.

#### Physical Modeling Sound Synthesis
- **[Silvin Willemsen (ADC 2024) — *Challenges in Real-Time Physical Modelling for Sound Synthesis* (YouTube)](https://www.youtube.com/watch?v=6MCS34QsyDQ)** — Practical talk on bringing FDTD and mass-spring physical models into real-time audio plugins.
- **[Silvin Willemsen (Baby Audio) — *The Science Behind Atoms* (YouTube)](https://www.youtube.com/watch?v=AXaq4UhevU4)** — Accessible visual walkthrough of a real-world mass-spring physical modeling synthesizer.
- **[Julius O. Smith III — *Physical Audio Signal Processing* (CCRMA, Stanford)](https://ccrma.stanford.edu/~jos/pasp/)** — Free online textbook covering mass-spring models, finite-difference schemes, and modal synthesis for musical instruments.

---

Ready to dive in? Head to **[Part 1 — A Single Mass on a Spring](01-mass-spring.md)**.
