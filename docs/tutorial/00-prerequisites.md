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

## Part 2: From One Oscillator to a Vibrating Plate

Before reading [Part 2](02-linear-plate.md), here are the new symbols and five core ideas that turn a 2D vibrating metal plate into a bank of independent Part 1 oscillators.

### Notation Cheat Sheet

| Symbol | Meaning in this tutorial | Watch out for |
|---|---|---|
| $w(x, y, t)$ | Transverse (out-of-plane) displacement of the plate | Now depends on **space** $(x, y)$ as well as time $t$. |
| $\nabla^2,\; \nabla^4$ | Laplacian ($\frac{\partial^2}{\partial X^2} + \frac{\partial^2}{\partial Y^2}$) and biharmonic operator $(\nabla^2)^2$ | $\nabla^4$ takes **fourth-order** spatial derivatives (bending stiffness). |
| $D$ | Bending stiffness (flexural rigidity) parameter | Controls how stiff the plate is against bending. |
| $\alpha$ | Aspect ratio of the rectangle, $\alpha = L_y / L_x$ | $\alpha = 1$ is a square; irrational-like ratios (e.g., $1.37$) prevent modes from overlapping. |
| $m, n$ | Mode indices along $x$ and $y$ ($1, 2, 3, \dots$) | Count how many half-waves fit along each edge. |
| $\Phi_{mn}(x, y)$ | Spatial mode shape (eigenfunction), $\sin(m\pi x)\sin(n\pi y)$ | Fixed pattern in space — does **not** depend on time. |
| $q_i(t)$ | Modal coordinate (amplitude of mode $i$ at time $t$) | Plays the exact same role as $q(t)$ in Part 1, one per mode. |
| $e_i$ | Strike weight, $\Phi_i(x_s, y_s)$ | How strongly a blow at $(x_s, y_s)$ excites mode $i$. |
| $o_{L,i},\; o_{R,i}$ | Left / right pickup weights, $\Phi_i(x_L, y_L)$ and $\Phi_i(x_R, y_R)$ | How strongly mode $i$ shows up at each stereo listening point. |

!!! note "Watch out for $k$ again!"
    In Part 1, $k = 1/f_s$ meant the discrete time step. In continuous wave and plate derivations below, textbooks traditionally use **$k$** (and $k_x, k_y$) for **wavenumber** (spatial frequency, $2\pi / \text{wavelength}$). We write $\beta$ for the continuous wavenumber below so it never clashes with the time step $k = 1/f_s$.

---

### 1. Where $\Phi_{mn}(x, y) = \sin(m\pi x)\sin(n\pi y)$ Comes From (Navier's Solution)

The formula $\Phi_{mn}(x, y) = \sin(m\pi x)\sin(n\pi y)$ in [Part 2](02-linear-plate.md) is one of the most famous closed-form results in acoustics and elasticity — known as **Navier's solution** for a **simply supported rectangular plate**.

Here is how it is derived from the free Kirchhoff–Love plate equation ($F = 0$) on a rectangle $X \in [0, L_x]$, $Y \in [0, L_y]$:

1. **Separate time and space:**
    Assume a single standing-wave mode $w(X, Y, t) = \Phi(X, Y)\cos(\omega t)$. The time derivative $\partial^2 / \partial t^2$ turns into $-\omega^2$, leaving a purely spatial eigenvalue problem:

    $$
    D\,\nabla^4 \Phi = \omega^2 \Phi \quad \Longleftrightarrow \quad \nabla^4 \Phi = \beta^4 \Phi \qquad \left(\beta^4 = \frac{\omega^2}{D}\right)
    $$

2. **Apply simply supported boundary conditions:**
    "Simply supported" means the edges are pinned so they cannot move up or down ($\Phi = 0$), while they are free to tilt (zero bending moment). Along the edges $X = 0, L_x$, $\Phi = 0$ everywhere along the edge implies $\partial^2 \Phi / \partial Y^2 = 0$, so zero bending moment reduces to $\partial^2 \Phi / \partial X^2 = 0$ as well (and symmetrically on $Y = 0, L_y$). Together, all four edges satisfy:

    $$
    \Phi = 0 \quad \text{and} \quad \nabla^2 \Phi = \frac{\partial^2 \Phi}{\partial X^2} + \frac{\partial^2 \Phi}{\partial Y^2} = 0
    $$

3. **Factor the 4th-order equation down to 2nd-order:**
    Factor $\nabla^4 \Phi = \beta^4 \Phi$ as:

    $$
    (\nabla^2 - \beta^2)(\nabla^2 + \beta^2)\Phi = 0
    $$

    Let $\psi = (\nabla^2 + \beta^2)\Phi$. On the boundary, both $\Phi = 0$ and $\nabla^2 \Phi = 0$, so $\psi = 0$ there too. The only solution to $(\nabla^2 - \beta^2)\psi = 0$ that vanishes on the boundary is $\psi \equiv 0$ (multiplying by $\psi$ and integrating by parts gives $-\iint (\lvert\nabla\psi\rvert^2 + \beta^2 \psi^2)\,dA = 0$). That collapses the 4th-order plate problem into the familiar **2D Helmholtz equation** (the same spatial equation as a rectangular drumhead):

    $$
    \nabla^2 \Phi + \beta^2 \Phi = 0 \qquad (\Phi = 0 \text{ on the boundary})
    $$

4. **Separate $X$ and $Y$ and normalize coordinates:**
    Writing $\Phi(X, Y) = \phi_X(X)\,\phi_Y(Y)$ splits the equation into two 1D oscillators:

    $$
    \phi_X'' + \beta_x^2 \phi_X = 0, \qquad \phi_Y'' + \beta_y^2 \phi_Y = 0 \qquad (\beta_x^2 + \beta_y^2 = \beta^2)
    $$

    The only solutions that vanish at both ends ($0$ and $L_x$, or $0$ and $L_y$) are sine waves with $\beta_x = m\pi / L_x$ and $\beta_y = n\pi / L_y$ ($m, n \in \{1, 2, 3, \dots\}$). Switching to dimensionless coordinates $x = X / L_x \in [0, 1]$ and $y = Y / L_y \in [0, 1]$ gives:

    $$
    \Phi_{mn}(x, y) = \sin(m\pi x)\,\sin(n\pi y)
    $$

    And because $\omega_{mn} = \sqrt{D}\,\beta^2 = \sqrt{D}\,(\beta_x^2 + \beta_y^2)$, the natural frequencies fall right out at the same time:

    $$
    f_{mn} \propto \frac{m^2}{L_x^2} + \frac{n^2}{L_y^2} \propto m^2 + \frac{n^2}{\alpha^2} \qquad \left(\alpha = \frac{L_y}{L_x}\right)
    $$

!!! note "Why is simply supported the textbook default?"
    Simply supported edges are practically the **only** boundary condition for a rectangular plate where the modes factor cleanly into elementary functions. For **clamped** (glued flat) or **free** (hanging in air) edges, $(\nabla^2 + \beta^2)\Phi = 0$ no longer separates out, so exact closed-form elementary solutions do not exist and you need numerical methods (such as FEM) or approximations.

---

### 2. Membranes vs. Plates: Dispersion & Constant Mode Density

Both a **membrane** (a drumhead) and a **plate** (a cymbal, gong, or sheet of steel) are thin 2D surfaces, and on a simply supported rectangle they even share the exact same mode shapes $\sin(m\pi x)\sin(n\pi y)$. Yet they sound completely different because their **restoring forces** are different — the 2D analogue of **a string (tension)** vs. **a xylophone bar (stiffness)**.

| Property | Membrane (Drumhead) | Plate (Metal Sheet / Gong) |
|---|---|---|
| **Restoring force** | External **tension** pulling the edge | Internal **bending stiffness** |
| **Governing PDE** | $\dfrac{\partial^2 w}{\partial t^2} = c^2 \nabla^2 w$ (2nd-order) | $\dfrac{\partial^2 w}{\partial t^2} = -D \nabla^4 w$ (4th-order) |
| **Dispersion relation** | $\omega = c\,\beta$ | $\omega = \sqrt{D}\,\beta^2$ |
| **Wave speed** | Constant across frequencies (**non-dispersive**) | **Faster at higher frequencies** (**dispersive**) |
| **Rectangular frequency ratio** | $f_{mn} \propto \sqrt{m^2 + n^2/\alpha^2}$ | $f_{mn} \propto m^2 + n^2/\alpha^2$ |
| **Mode density** (modes per Hz) | Grows linearly with frequency ($\propto f$) | **Roughly constant** across all frequencies |
| **Edge support** | Must be clamped/stretched under tension | Can vibrate even with completely free edges |

#### Why 2nd-order vs. 4th-order?

- A **membrane** pulls back in proportion to local **curvature** ($\nabla^2 w$).
- A **plate** resists bending with a bending moment proportional to curvature ($\nabla^2 w$), and the resulting transverse restoring force is the second derivative of that moment — giving **four** spatial derivatives ($\nabla^4 w$). Short wavelengths (large $\beta$) bend sharply and feel dramatically stiffer, so high-frequency bending waves travel faster ($v_p = \omega / \beta = \sqrt{D}\,\beta \propto \sqrt{f}$). That dispersion smears a sharp impact into a bright, shimmery metallic attack as high frequencies outrun low frequencies.

#### Wait: if high frequencies spread out faster, why is a plate's mode density *constant*?

Two opposing effects cancel out **exactly** in a 2D plate! Let $r = \sqrt{m^2 + n^2}$ be the distance from the origin in $(m, n)$ mode space (proportional to wavenumber $\beta$):

1. **Dispersion stretches the frequency axis (pushes density down):**
    Since $f \propto v \cdot r$ and a plate has $v \propto r$, we get $f \propto r^2$. Taking a small step $dr$ spreads frequencies over a wider band $df \propto r\,dr$. In 1D (a xylophone bar, where modes sit on a line $m = 1, 2, 3, \dots$), frequencies go $1, 4, 9, 16, \dots$ and get **sparser** at high frequencies.

2. **Two dimensions pack more $(m, n)$ pairs at larger $r$ (pushes density up):**
    In 2D, the number of integer pairs $(m, n)$ inside a thin ring of radius $r$ and width $dr$ is proportional to the ring's area: $dN \propto r\,dr$.

Divide the two to get the number of modes per Hz ($dN / df$):

- **Membrane** ($f \propto r \implies df \propto dr$):

    $$
    \frac{dN}{df} \propto \frac{r\,dr}{dr} = r \propto f \qquad \text{(gets denser and denser at high frequencies)}
    $$

- **Plate** ($f \propto r^2 \implies df \propto r\,dr$):

    $$
    \frac{dN}{df} \propto \frac{r\,dr}{r\,dr} = \text{constant} \qquad \text{(the } r \text{ factors cancel cleanly!)}
    $$

| Object | Dimension effect ($dN$) | Speed / dispersion ($df$) | Mode density ($dN / df$) |
|---|---|---|---|
| **String (1D)** | Constant ($dr$) | Constant ($dr$) | **Constant** (harmonic overtones) |
| **Bar (1D)** | Constant ($dr$) | Stretches by $r$ ($r\,dr$) | **Gets sparser** ($\propto 1/\sqrt{f}$) |
| **Membrane (2D)** | Grows by $r$ ($r\,dr$) | Constant ($dr$) | **Gets denser** ($\propto f$) |
| **Plate (2D)** | Grows by $r$ ($r\,dr$) | Stretches by $r$ ($r\,dr$) | **Cancels to a constant** |

This uniform mode density from bass to treble — combined with metallic dispersion — is also why classic studio **plate reverbs** (like the EMT 140) use a large sheet of steel rather than a stretched membrane.

!!! tip "Real instruments sit in between"
    A real object can have **both** tension and bending stiffness: $\partial_{tt} w = c^2 \nabla^2 w - D \nabla^4 w$. Thick piano strings pick up slight inharmonicity from stiffness at high partials, and conversely a thin gong or cymbal struck hard stretches itself in-plane — creating temporary **tension** (a membrane-like effect) that bends pitch and couples modes together (coming up in [Part 3](03-pitch-glide.md) and [Part 4](04-shimmer-cascade.md)).

---

### 3. Modal Decomposition: Projection In, Sum Out

Modal decomposition converts one 2D partial differential equation into $M$ completely independent 1D oscillators:

$$
w(x, y, t) = \sum_{j=1}^{M} q_j(t)\,\Phi_j(x, y)
$$

Three questions naturally come up when seeing this for the first time.

#### Can symmetric sine waves describe asymmetric motion?

Every individual $\Phi_{mn}(x, y)$ looks neat and symmetric around the center $(0.5, 0.5)$ — so does summing them assume the plate can only vibrate symmetrically?

**No.** Summing **symmetric** (odd $m$) and **antisymmetric** (even $m$) modes creates arbitrarily asymmetric shapes. Even in 1D with just two modes:

```text
  Mode 1 (symmetric)     :   +    +       ╭─────╮
  Mode 2 (antisymmetric) :   +    -       ╭─╮   ╰─╯
  ──────────────────────────────────────────────────
  Sum    (asymmetric!)   :  ++    0       ╭──╮_____
```

On the left half, $(+) + (+) = \text{tall bump}$; on the right half, $(+) + (-) = \text{cancellation}$. With enough modes (Fourier **completeness**), any shape that vanishes on the boundary — even a sharp dent near one corner right after a mallet strike — can be built from the same set of $\Phi_{mn}$ basis shapes.

Changing the strike position $(x_s, y_s)$ does **not** produce the same vibration: it changes the **mix and signs** of the weights $e_{mn} = \Phi_{mn}(x_s, y_s)$.

- Striking dead center $(0.5, 0.5)$ gives $e_{mn} = 0$ for every even $m$ or $n$, so only symmetric modes ring.
- Striking left of center excites symmetric and antisymmetric modes with matching signs on the left, concentrating the initial push right where the mallet lands.
- Striking right of center flips the sign of the antisymmetric modes, concentrating the initial push on the right instead.

*(The actual approximations in the model are the simply supported boundary condition and truncating the infinite sum to a finite number of audible modes — 48 in Part 2.)*

#### Why spatial derivatives disappear

Why does substituting $w = \sum_j q_j(t)\,\Phi_j$ make $\nabla^4$ vanish? Because differentiating a sine wave **twice** returns the same sine wave times a constant ($\sin \to \cos \to -\sin$). With $\beta_x = m\pi / L_x$ and $\beta_y = n\pi / L_y$:

$$
\frac{\partial^2 \Phi_{mn}}{\partial X^2} = -\beta_x^2\,\Phi_{mn}, \qquad
\frac{\partial^2 \Phi_{mn}}{\partial Y^2} = -\beta_y^2\,\Phi_{mn}
$$

Adding them gives $\nabla^2 \Phi_{mn} = -(\beta_x^2 + \beta_y^2)\,\Phi_{mn}$, and applying $\nabla^2$ a second time pulls out the same constant again:

$$
D\,\nabla^4 \Phi_{mn} = D(\beta_x^2 + \beta_y^2)^2\,\Phi_{mn} = \omega_{mn}^2\,\Phi_{mn}
$$

Plugging $w = \sum_j q_j(t)\,\Phi_j$ into $\partial_{tt} w + D\nabla^4 w = F$:

- $\partial_{tt}$ acts only on $q_j(t) \implies \sum_j \ddot{q}_j\,\Phi_j$
- $D\nabla^4$ acts only on $\Phi_j \implies \sum_j q_j\,(\omega_j^2 \Phi_j)$

Combining them leaves **no spatial derivatives anywhere**:

$$
\sum_{j=1}^{M} \bigl(\ddot{q}_j(t) + \omega_j^2 q_j(t)\bigr)\,\Phi_j(x, y) = F(x, y, t)
$$

That is the entire point of choosing eigenfunctions: they turn a messy differential operator ($D\nabla^4$) into plain multiplication by a number ($\omega_j^2$).

#### Isolating one mode via orthogonality

Right now, all $M$ modes are still mixed together in one equation:

$$
(\ddot{q}_1 + \omega_1^2 q_1)\Phi_1 + (\ddot{q}_2 + \omega_2^2 q_2)\Phi_2 + (\ddot{q}_3 + \omega_3^2 q_3)\Phi_3 + \cdots = F
$$

How do we extract **just** mode 2? Think of ordinary 3D vectors: if $a\,\vec{e}_x + b\,\vec{e}_y + c\,\vec{e}_z = \vec{v}$ and you want $b$ alone, you take the **dot product** with $\vec{e}_y$. The perpendicular axes vanish ($\vec{e}_x \cdot \vec{e}_y = \vec{e}_z \cdot \vec{e}_y = 0$) and only $\vec{e}_y \cdot \vec{e}_y = 1$ survives.

For functions on $[0, 1]^2$, **"multiply two functions and integrate over the whole plate"** is the exact analogue of the dot product:

- **Different modes ($i \ne j$):** Take $\sin(\pi x)\sin(2\pi x)$ on $[0, 1]$. On the left half it is positive; on the right half it is an identical negative mirror image, so the total area cancels out to **$0$**.
- **Same mode ($i = j$):** $\sin^2(m\pi x) \ge 0$ everywhere, so nothing cancels — its area in 1D is $1/2$, and in 2D it is $\frac{1}{2} \times \frac{1}{2} = \frac{1}{4}$.

$$
\iint_{[0,1]^2} \Phi_i(x, y)\,\Phi_j(x, y)\,dx\,dy = \begin{cases} 1/4 & (i = j) \\ 0 & (i \ne j) \end{cases}
$$

Now multiply both sides of the mixed equation by $\Phi_2(x, y)$ and integrate over $[0, 1]^2$. Because $q_j(t)$ depends only on time, it pulls straight outside the spatial integral:

$$
(\ddot{q}_1 + \omega_1^2 q_1)\underbrace{\iint \Phi_1 \Phi_2\,dA}_{=\,0}
+ (\ddot{q}_2 + \omega_2^2 q_2)\underbrace{\iint \Phi_2 \Phi_2\,dA}_{=\,1/4}
+ (\ddot{q}_3 + \omega_3^2 q_3)\underbrace{\iint \Phi_3 \Phi_2\,dA}_{=\,0} + \cdots
= \iint F\,\Phi_2\,dA
$$

Every term except $j = 2$ vanishes! The common factor $1/4$ is absorbed into the force scaling, leaving $M$ completely decoupled 1D oscillators (with damping $2\sigma_i \dot{q}_i$ added):

$$
\ddot{q}_i + 2\sigma_i \dot{q}_i + \omega_i^2 q_i = e_i\,f(t)
$$

#### Projection In & Sum Out

```text
               [Projection In]         [M independent oscillators]         [Sum Out]
             × e_i = Φ_i(x_s, y_s)                                    ╭── × o_{L,i} ──▶ Left
Mallet f(t) ───────────────────────▶  Mode i (ω_i, σ_i, q_i(t))  ────┤
                                                                      ╰── × o_{R,i} ──▶ Right
```

- **Projection In (strike weight):** A mallet hitting one point $(x_s, y_s)$ is modeled as a point force $F(x, y, t) = f(t)\,\delta(x - x_s)\,\delta(y - y_s)$. Projecting it onto $\Phi_i$ simply evaluates the mode shape at the strike point: $e_i = \Phi_i(x_s, y_s)$. Hitting a **nodal line** ($\Phi_i = 0$) leaves that mode completely silent.
- **Sum Out (pickup weights):** To listen at two pickup points $(x_L, y_L)$ and $(x_R, y_R)$, plug those coordinates back into the sum using **velocity** $\dot{q}_i$ (not displacement $q_i$ — radiated sound pressure is proportional to how fast the plate pushes air, not where it sits). Because $o_{L,i} = \Phi_i(x_L, y_L)$ and $o_{R,i} = \Phi_i(x_R, y_R)$ differ in both magnitude and sign ($\pm$ phase) from mode to mode, you get a rich stereo image automatically with zero extra effects.

---

### 4. Frequency-Dependent Damping: Why Linear $\sigma(f)$ Works

In [Part 2](02-linear-plate.md), we linearly interpolate the decay rate $\sigma(f)$ between $0\text{ Hz}$ and $5\text{ kHz}$:

$$
\sigma(f) = \sigma_0 + (\sigma_{5\text{k}} - \sigma_0)\frac{f}{5000}
$$

Is a straight line physically reasonable? For audio synthesis, **yes — it is the standard model**, for three reasons:

1. **It matches the standard damped plate PDE exactly:**
    In physical-modeling synthesis (e.g., Bilbao's *Numerical Sound Synthesis*), frequency-dependent loss is typically written as $2\sigma_0 w_t - 2\sigma_1 \nabla^2 w_t$. Under modal decomposition, $-\nabla^2 \Phi_i = \beta_i^2 \Phi_i$, and because a plate has $\beta_i^2 \propto f_i$, each mode's decay rate becomes $\sigma(f_i) = \sigma_0 + \sigma_1 \beta_i^2 = \sigma_0 + c\,f_i$ — **strictly linear in $f$**.
2. **It matches constant-$Q$ structural damping:**
    Over wide bands, internal friction in metals loses a roughly constant fraction $\eta = 1/Q$ of energy per cycle. Since a mode oscillates $f$ times per second, $\sigma = \pi \eta f$ is linear in $f$, and $\sigma_0$ adds a frequency-independent baseline from mounting/air-viscosity losses.
3. **Interpolating $\sigma$ (not $T_{60}$) never blows up at high frequencies:**
    If you interpolated $T_{60}(f)$ directly down a straight line, extrapolating past $5\text{ kHz}$ would soon hit $T_{60} \le 0$ and make modes explode. Interpolating $\sigma = \ln(1000)/T_{60}$ keeps $\sigma(f) > 0$ at every frequency so $T_{60}(f)$ smoothly tapers toward zero ($8.0\text{ s}$ at $0\text{ Hz}$, $1.5\text{ s}$ at $5\text{ kHz}$, $\approx 0.82\text{ s}$ at $10\text{ kHz}$, $\approx 0.43\text{ s}$ at $20\text{ kHz}$).

*(Real metal plates do deviate from a perfect line: thermoelastic damping peaks near a thickness-dependent Zener frequency, air-radiation losses jump above the coincidence frequency where bending-wave speed passes the speed of sound in air, and mounting quirks cause mode-to-mode scatter. For synthesis, linear $\sigma(f)$ captures the essential high-frequency shimmer decay cleanly with just two intuitive parameters.)*

---

### 5. Parameters of `build_plate`

In [`crates/dora-tutorial/examples/02_linear_plate.rs`](https://github.com/yutannihilation/dora/blob/main/crates/dora-tutorial/examples/02_linear_plate.rs), the plate bank is constructed with:

```rust
let mut modes = build_plate(180.0, 1.37, 48, 8.0, 1.5, (0.37, 0.41));
```

| Parameter | Example | Meaning | Effect on the sound |
|---|---|---|---|
| `f0` | `180.0` | Fundamental frequency $f_{11}$ (Hz) | Overall pitch/size of the plate. Divided by `norm = 1 + 1/alpha²` so mode $(1, 1)$ lands at exactly `f0`. |
| `alpha` | `1.37` | Aspect ratio $\alpha = L_y / L_x$ | Spacing of overtones. `1.0` (square) makes $(m, n)$ and $(n, m)$ coincide; `1.37` spreads them apart into dense metallic partials. |
| `count` | `48` | Number of modes $M$ | Takes the lowest `count` modes below `0.45 * SAMPLE_RATE` from $(m, n) \in [1, 20]^2$. More modes add brighter upper shimmer at linear CPU cost. |
| `decay_low_s` | `8.0` | $T_{60}$ at $0\text{ Hz}$ (seconds) | Converted to $\sigma_0 = \ln(1000) / \text{decay\_low\_s}$. Controls how long the low-frequency body rings. |
| `decay_5k_s` | `1.5` | $T_{60}$ at $5\text{ kHz}$ (seconds) | Converted to $\sigma_{5\text{k}} = \ln(1000) / \text{decay\_5k\_s}$ and linearly extrapolated across frequency. Shorter than `decay_low_s` so high partials fade faster. |
| `strike_pos` | `(0.37, 0.41)` | Normalized strike point $(x_s, y_s) \in [0, 1]^2$ | Evaluated via $\Phi_{mn}(x_s, y_s)$ to set each mode's `strike` weight. Off-center coordinates avoid nodal lines like $(0.5, 0.5)$ so both even and odd modes ring. |

*(The stereo listening points `pickup_left = (0.23, 0.61)` and `pickup_right = (0.71, 0.33)` are fixed inside `build_plate` and evaluated the same way to set `out_left` and `out_right`.)*

---

### Helpful Websites, Videos & Further Reading (Part 2)

#### PDEs, Fourier Series & Orthogonality
- **[3Blue1Brown — *But what is a partial differential equation?* (YouTube)](https://www.youtube.com/watch?v=ly4S0oi3Yz8)** — Visual intuition for PDEs and how spatial curvature (second derivatives) drives wave and heat motion.
- **[3Blue1Brown — *But what is a Fourier series? From heat flow to drawing with circles* (YouTube)](https://www.youtube.com/watch?v=r6sGWTCMz2k)** — Explains how arbitrary shapes decompose into independent sine waves via orthogonality.

#### Vibrating Plates, Membranes & Modal Synthesis
- **[Wikipedia — Vibration of plates](https://en.wikipedia.org/wiki/Vibration_of_plates)** & **[Kirchhoff–Love plate theory](https://en.wikipedia.org/wiki/Kirchhoff%E2%80%93Love_plate_theory)** — Reference derivations of the biharmonic plate equation and boundary conditions (simply supported, clamped, free).
- **[Wikipedia — Vibrations of a circular membrane](https://en.wikipedia.org/wiki/Vibrations_of_a_circular_membrane)** & **[Chladni figures](https://en.wikipedia.org/wiki/Chladni_figures)** — Visual comparisons of 2D nodal lines on membranes and metal plates.
- **[Julius O. Smith III — *Physical Audio Signal Processing* (CCRMA, Stanford)](https://ccrma.stanford.edu/~jos/pasp/)** — Covers modal representation, parallel resonator banks, and dispersive plates/bars for sound synthesis.

---

Ready to dive in? Head to **[Part 1 — A Single Mass on a Spring](01-mass-spring.md)** or **[Part 2 — From One Oscillator to a Vibrating Plate](02-linear-plate.md)**.
