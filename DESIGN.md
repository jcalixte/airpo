# Airpo v1 — Design (QFD)

Design of Airpo v1: one **Monitor** (ESP32-C6 + SCD41 + SEN55 + BMP280) publishing **Snapshots** to a self-hosted MQTT broker, checked with `mosquitto_sub`. The backend, web app, Android app and **Alerts** are out of scope and come later. Relies on [CONTEXT.md](./CONTEXT.md), [ADR 0001](./docs/adr/0001-rust-std-on-esp-idf.md) and [ADR 0002](./docs/adr/0002-self-hosted-mqtt-json-snapshots.md).

Strength weights used in matrices: **9** strong, **3** medium, **1** weak, blank none.

---

## House of Quality

Basement rows: target, difficulty (1–5), absolute weight (§5 Σ), relative weight %. Perception zone: §3 goal ratings. Roof: §6 (`++` ◎, `+` ○, `-` ×, `--` ⊗).

```tikz
% =====================================================================
% QFD "House of Quality" preamble
% =====================================================================
% Usage:
%   \begin{document}
%   \begin{qfdhouse}
%     % WHATs at ({\qfdLeftEdge + 0.1}, {-\r + 0.5})
%     % Importance at ({-\qfdImpW/2}, {-\r + 0.5})
%     % HOWs rotated 90 at ({\c - 0.5}, 0.15)
%     % Relations in cells with [qfdrel/S], [qfdrel/M], [qfdrel/W]
%     % Roof correlations at (C-i-j)
%     % Perception markers at ({\qfdNH + (s+0.5)*\qfdCmpW/6}, {-\r + 0.5})
%     % Basement: target / difficulty / abs weight / rel weight, per HOW
%   \end{qfdhouse}
%   \end{document}
%
% NB: in node text, use $<$ / $>$ for less-than / greater-than under
% OT1 encoding; bare < and > render as Spanish ¡ ¿.
% =====================================================================

\usetikzlibrary{arrows.meta, positioning, shapes.geometric, shapes.misc, calc, fit, backgrounds}

% Toggles — flip before \begin{qfdhouse} to hide sections.
\newif\ifqfdshowroof          \qfdshowrooftrue
\newif\ifqfdshowbasement      \qfdshowbasementtrue
\newif\ifqfdshowcompetitive   \qfdshowcompetitivetrue
\newif\ifqfdshowlegend        \qfdshowlegendtrue
\newif\ifqfdshowimportance    \qfdshowimportancetrue
\newif\ifqfdshowcorrlegend    \qfdshowcorrlegendtrue
\newif\ifqfdshowevallegend    \qfdshowevallegendtrue
\newif\ifqfdshowtitle         \qfdshowtitletrue   % title block above the roof

% Dimensions — override before \begin{qfdhouse} to resize.
\def\qfdNW{5}           % number of WHATs (rows)
\def\qfdNH{5}           % number of HOWs (columns)
\def\qfdWhatW{4.0}      % width of WHATs column
\def\qfdImpW{0.9}       % width of importance column
\def\qfdCmpW{3}         % width of perception zone
\def\qfdHdrH{2.6}       % height of column-titles band
\def\qfdBasementN{4}    % number of basement rows

% Titles & labels — override before \begin{qfdhouse}.
\def\qfdWhatsTitle{Customer needs}
\def\qfdImpTitle{Imp.\ \%}
\def\qfdPerceptionTitle{Comparative evaluation}
\def\qfdPoorLabel{poor}
\def\qfdExcellentLabel{excellent}
\def\qfdAltOneLabel{Our product}    % highlighted in legend
\def\qfdAltTwoLabel{Competitor A}
\def\qfdAltThreeLabel{Competitor B}
\def\qfdRelTitle{Relation}
\def\qfdCorrTitle{Correlation}
\def\qfdEvalTitle{Evaluation}

% Title block above the roof — set both to name the house. Leave
% \qfdProjectTitle empty (default) to draw no title at all.
\def\qfdProjectTitle{}  % project / feature name (large, bold)
\def\qfdConcept{}       % concept in one sentence; \textbf{} the keywords

% Styles.
\tikzset{
  qfdthin/.style ={line width=0.35pt},
  qfdmed/.style  ={line width=0.7pt},
  qfdstrong/.style={circle, draw, fill=black,
                    minimum size=7pt, inner sep=0pt},
  qfdmod/.style  ={circle, draw,
                    minimum size=7pt, inner sep=0pt, line width=0.8pt},
  qfdweak/.style ={regular polygon, regular polygon sides=3, draw,
                    minimum size=8.5pt, inner sep=0pt, line width=0.7pt},
  qfdrel/.is choice,
  qfdrel/S/.style={qfdstrong},
  qfdrel/M/.style={qfdmod},
  qfdrel/W/.style={qfdweak},
  % Three perception-zone alternatives. Index 1 is emphasised.
  qfdalt1mk/.style={circle, draw, fill=black,
                    minimum size=6pt, inner sep=0pt, line width=1pt},
  qfdalt1ln/.style={line width=1.2pt},
  qfdalt2mk/.style={regular polygon, regular polygon sides=3, draw,
                    fill=black, minimum size=6pt, inner sep=0pt,
                    line width=0.7pt},
  qfdalt2ln/.style={line width=0.7pt, dashed},
  qfdalt3mk/.style={rectangle, draw, fill=black,
                    minimum size=5pt, inner sep=0pt, line width=0.7pt},
  qfdalt3ln/.style={line width=0.7pt, dotted},
}

% --- Grid lines for every zone. ---
\newcommand{\qfdDrawGrid}{%
  \foreach \c in {1,...,\qfdNHm} \draw[qfdthin] (\c, 0) -- (\c, -\qfdNW);
  \foreach \r in {1,...,\qfdNWm} \draw[qfdthin] (0, -\r) -- (\qfdNH, -\r);
  \foreach \r in {1,...,\qfdNWm}
    \draw[qfdthin] (\qfdLeftEdge, -\r) -- (0, -\r);
  \ifqfdshowroof
    \foreach \c in {1,...,\qfdNHm}
      \draw[qfdthin] (\c, 0) -- (\c, \qfdHdrH);
  \fi
  \ifqfdshowcompetitive
    \foreach \r in {1,...,\qfdNWm}
      \draw[qfdthin] (\qfdNH, -\r) -- (\qfdNH+\qfdCmpW, -\r);
  \fi
  \ifqfdshowbasement
    \foreach \r in {1,...,\qfdBasementN}
      \draw[qfdthin] (0, -\qfdNW-\r) -- (\qfdNH, -\qfdNW-\r);
    \foreach \c in {1,...,\qfdNHm}
      \draw[qfdthin] (\c, -\qfdNW) -- (\c, -\qfdNW-\qfdBasementN);
  \fi
}

% --- Roof: diagonal grid + named coordinates (C-i-j) for correlations. ---
\newcommand{\qfdDrawRoof}{%
  \ifqfdshowroof
    \foreach \k in {1,...,\qfdNHm} {%
      \pgfmathsetmacro{\rx}{(\k+\qfdNH)/2}
      \pgfmathsetmacro{\ry}{\qfdHdrH + (\qfdNH-\k)/2}
      \pgfmathsetmacro{\lx}{\k/2}
      \pgfmathsetmacro{\ly}{\qfdHdrH + \k/2}
      \draw[qfdthin] (\k, \qfdHdrH) -- (\rx, \ry);
      \draw[qfdthin] (\k, \qfdHdrH) -- (\lx, \ly);
    }%
    \draw[qfdmed] (0, \qfdHdrH)
       -- (\qfdNH/2, \qfdApexY) -- (\qfdNH, \qfdHdrH);
    \foreach \i in {1,...,\qfdNH}
      \foreach \k in {1,...,\qfdNH} {%
        \pgfmathtruncatemacro{\jj}{\i+\k}
        \ifnum\jj>\qfdNH\relax\else
          \pgfmathsetmacro{\xx}{\i + \k/2 - 0.5}
          \pgfmathsetmacro{\yy}{\qfdHdrH + \k/2}
          \coordinate (C-\i-\jj) at (\xx, \yy);
        \fi
      }%
  \fi
}

% --- Perception scale 0..5 + poor/excellent endpoints + zone title. ---
\newcommand{\qfdDrawScale}{%
  \ifqfdshowcompetitive
    \foreach \tk in {0,1,2,3,4,5} {%
      \pgfmathsetmacro{\tx}{\qfdNH + (\tk+0.5)*\qfdCmpW/6}
      \node[anchor=south, font=\scriptsize] at (\tx, 0.02) {\tk};
    }%
    \node[anchor=south, font=\scriptsize\bfseries, align=center]
         at ({\qfdNH + \qfdCmpW/2}, 0.7) {\qfdPerceptionTitle};
    \node[anchor=north, font=\scriptsize\itshape]
         at ({\qfdNH + 0.45}, -\qfdNW) {\qfdPoorLabel};
    \node[anchor=north, font=\scriptsize\itshape]
         at ({\qfdNH + \qfdCmpW - 0.45}, -\qfdNW) {\qfdExcellentLabel};
  \fi
}

% --- Importance title (left) and WHATs title (header band). ---
\newcommand{\qfdDrawZoneTitles}{%
  \ifqfdshowimportance
    \node[rotate=90, anchor=west, font=\footnotesize\bfseries]
         at ({-\qfdImpW/2}, 0.12) {\qfdImpTitle};
  \fi
  \node[font=\scriptsize\bfseries, align=center, text width=\qfdWhatW cm]
       at ({\qfdLeftEdge + \qfdWhatW/2},
           {\ifqfdshowroof \qfdHdrH/2 \else 0.6 \fi}) {\qfdWhatsTitle};
}

% --- Title + concept subtitle, centred above the roof apex. ---
\newcommand{\qfdDrawTitle}{%
  \ifqfdshowtitle
    \ifx\qfdProjectTitle\empty\else
      \pgfmathsetmacro{\qfdTitleX}{\qfdNH/2}
      \pgfmathsetmacro{\qfdTitleY}{\ifqfdshowroof \qfdApexY \else \qfdHdrH \fi + 0.9}
      \pgfmathsetmacro{\qfdSubW}{\qfdNH + 2}    % pre-computed (braces don't do arithmetic)
      \node[anchor=south, font=\large\bfseries, align=center]
           at (\qfdTitleX, \qfdTitleY) {\qfdProjectTitle};
      \ifx\qfdConcept\empty\else
        \node[anchor=north, font=\footnotesize\itshape, align=center,
              text width=\qfdSubW cm]
             at (\qfdTitleX, {\qfdTitleY - 0.1}) {\qfdConcept};
      \fi
    \fi
  \fi
}

% --- Outer frames around each zone. ---
\newcommand{\qfdDrawFrames}{%
  \begin{scope}[qfdmed]
    \draw (\qfdLeftEdge, 0) rectangle (\qfdNH, -\qfdNW);
    \ifqfdshowimportance \draw (-\qfdImpW, 0) -- (-\qfdImpW, -\qfdNW); \fi
    \draw (0, 0) -- (0, -\qfdNW);
    \ifqfdshowroof
      \draw (0, 0) rectangle (\qfdNH, \qfdHdrH); \fi
    \ifqfdshowbasement
      \draw (0, -\qfdNW) rectangle (\qfdNH, -\qfdNW-\qfdBasementN); \fi
    \ifqfdshowcompetitive
      \draw (\qfdNH, 0) rectangle (\qfdNH+\qfdCmpW, -\qfdNW); \fi
  \end{scope}
}

% --- Legend on the right (Relations / Correlations / Evaluation). ---
\newcommand{\qfdDrawLegend}{%
  \ifqfdshowlegend
    \pgfmathsetmacro{\qfdLegX}{%
      \qfdNH + \ifqfdshowcompetitive \qfdCmpW + 0.7 \else 0.7 \fi}
    \pgfmathsetmacro{\qfdLegBottom}{%
      -2.05
      \ifqfdshowroof    \ifqfdshowcorrlegend - 2.55 \fi \fi
      \ifqfdshowcompetitive \ifqfdshowevallegend - 2.20 \fi \fi}
    \pgfmathsetmacro{\qfdLegY}{\qfdHdrH - 0.4}
    \begin{scope}[shift={(\qfdLegX, \qfdLegY)}]
      \draw[qfdmed, rounded corners=2pt]
        (-0.15, 0.4) rectangle (4.5, \qfdLegBottom);
      % Relations
      \node[anchor=west, font=\footnotesize\bfseries] at (0, 0.1)
        {\qfdRelTitle};
      \draw[qfdthin] (0, -0.15) -- (4.35, -0.15);
      \node[qfdstrong] at (0.22, -0.5)  {};
        \node[anchor=west] at (0.5, -0.5)  {Strong (9)};
      \node[qfdmod]    at (0.22, -0.95) {};
        \node[anchor=west] at (0.5, -0.95) {Medium (3)};
      \node[qfdweak]   at (0.22, -1.4)  {};
        \node[anchor=west] at (0.5, -1.4)  {Weak (1)};
      % Correlations (roof)
      \ifqfdshowroof \ifqfdshowcorrlegend
        \node[anchor=west, font=\footnotesize\bfseries] at (0, -2.10)
          {\qfdCorrTitle};
        \draw[qfdthin] (0, -2.35) -- (4.35, -2.35);
        \node[anchor=west] at (0, -2.70) {{$+\!+$}\quad very positive};
        \node[anchor=west] at (0, -3.05) {{$+$\phantom{$+$}}\quad positive};
        \node[anchor=west] at (0, -3.40) {{$-$\phantom{$-$}}\quad negative};
        \node[anchor=west] at (0, -3.75) {{$-\!-$}\quad very negative};
      \fi \fi
      % Evaluation (3 alternatives)
      \ifqfdshowcompetitive \ifqfdshowevallegend
        \pgfmathsetmacro{\qfdEvalTop}{%
          -2.10 \ifqfdshowroof\ifqfdshowcorrlegend - 2.55 \fi\fi}
        \node[anchor=west, font=\footnotesize\bfseries]
          at (0, \qfdEvalTop) {\qfdEvalTitle};
        \pgfmathsetmacro{\qfdEvalSep}{\qfdEvalTop - 0.25}
        \draw[qfdthin] (0, \qfdEvalSep) -- (4.35, \qfdEvalSep);
        \pgfmathsetmacro{\qfdLegA}{\qfdEvalTop - 0.55}
        \draw[qfdalt1ln] (0.05, \qfdLegA) -- (0.45, \qfdLegA);
          \node[qfdalt1mk] at (0.25, \qfdLegA) {};
          \node[anchor=west, font=\bfseries] at (0.55, \qfdLegA)
            {\qfdAltOneLabel};
        \pgfmathsetmacro{\qfdLegB}{\qfdEvalTop - 0.95}
        \draw[qfdalt2ln] (0.05, \qfdLegB) -- (0.45, \qfdLegB);
          \node[qfdalt2mk] at (0.25, \qfdLegB) {};
          \node[anchor=west] at (0.55, \qfdLegB) {\qfdAltTwoLabel};
        \pgfmathsetmacro{\qfdLegC}{\qfdEvalTop - 1.35}
        \draw[qfdalt3ln] (0.05, \qfdLegC) -- (0.45, \qfdLegC);
          \node[qfdalt3mk] at (0.25, \qfdLegC) {};
          \node[anchor=west] at (0.55, \qfdLegC) {\qfdAltThreeLabel};
      \fi \fi
    \end{scope}
  \fi
}

% --- The environment users wrap their content in. ---
\newenvironment{qfdhouse}{%
  \begin{tikzpicture}[x=1cm, y=1cm, font=\scriptsize,
                      line cap=round, line join=round]
  \ifqfdshowimportance
    \pgfmathsetmacro{\qfdLeftEdge}{-\qfdWhatW-\qfdImpW}
  \else
    \pgfmathsetmacro{\qfdLeftEdge}{-\qfdWhatW}
  \fi
  \pgfmathsetmacro{\qfdApexY}{\qfdHdrH + \qfdNH/2}
  \pgfmathtruncatemacro{\qfdNHm}{\qfdNH - 1}
  \pgfmathtruncatemacro{\qfdNWm}{\qfdNW - 1}
  \qfdDrawGrid
  \qfdDrawRoof
  \qfdDrawScale
  \qfdDrawZoneTitles
  \qfdDrawTitle
}{%
  \qfdDrawFrames
  \qfdDrawLegend
  \end{tikzpicture}%
}

\def\qfdNW{6}
\def\qfdNH{12}
\def\qfdWhatW{4.0}
\def\qfdHdrH{3.0}
\def\qfdWhatsTitle{Goals}
\def\qfdAltOneLabel{Airpo v1}
\def\qfdAltTwoLabel{AirLab}
\def\qfdAltThreeLabel{Do nothing}
\def\qfdProjectTitle{Airpo v1}
\def\qfdConcept{A DIY \textbf{ESP32} indoor air-quality \textbf{Monitor} publishing \textbf{Snapshots} to a \textbf{self-hosted} MQTT broker.}
\begin{document}
\begin{qfdhouse}
  \pgfmathsetmacro{\qfdWhatTextW}{\qfdWhatW - 0.2}
  \foreach \r/\t in {1/G1 Know when to act, 2/G2 Trust the numbers, 3/G3 Data stays at home, 4/G4 Runs untouched, 5/G6 Costs less, 6/G5 Learn Rust}
    \node[anchor=west, font=\scriptsize, text width=\qfdWhatTextW cm, align=left] at ({\qfdLeftEdge + 0.1}, {-\r + 0.5}) {\t};
  \foreach \r/\imp in {1/22, 2/17, 3/17, 4/15, 5/15, 6/13}
    \node[font=\scriptsize] at ({-\qfdImpW/2}, {-\r + 0.5}) {\imp};
  \foreach \c/\t in {1/LED latency, 2/Snapshot interval, 3/Delivery, 4/CO2 error, 5/Temp \& RH error, 6/Warm-up leaks, 7/3rd-party calls, 8/Resume time, 9/Days untouched, 10/OTA update, 11/Parts cost, 12/First Snapshot}
    \node[rotate=90, anchor=west, font=\scriptsize] at ({\c - 0.5}, 0.15) {\t};
  \node[qfdrel/S] at ({1 - 0.5}, {-1 + 0.5}) {};
  \node[qfdrel/M] at ({2 - 0.5}, {-1 + 0.5}) {};
  \node[qfdrel/M] at ({3 - 0.5}, {-1 + 0.5}) {};
  \node[qfdrel/S] at ({4 - 0.5}, {-1 + 0.5}) {};
  \node[qfdrel/W] at ({5 - 0.5}, {-1 + 0.5}) {};
  \node[qfdrel/M] at ({6 - 0.5}, {-1 + 0.5}) {};
  \node[qfdrel/M] at ({9 - 0.5}, {-1 + 0.5}) {};
  \node[qfdrel/W] at ({2 - 0.5}, {-2 + 0.5}) {};
  \node[qfdrel/S] at ({4 - 0.5}, {-2 + 0.5}) {};
  \node[qfdrel/S] at ({5 - 0.5}, {-2 + 0.5}) {};
  \node[qfdrel/S] at ({6 - 0.5}, {-2 + 0.5}) {};
  \node[qfdrel/M] at ({3 - 0.5}, {-3 + 0.5}) {};
  \node[qfdrel/S] at ({7 - 0.5}, {-3 + 0.5}) {};
  \node[qfdrel/M] at ({8 - 0.5}, {-3 + 0.5}) {};
  \node[qfdrel/S] at ({3 - 0.5}, {-4 + 0.5}) {};
  \node[qfdrel/S] at ({8 - 0.5}, {-4 + 0.5}) {};
  \node[qfdrel/S] at ({9 - 0.5}, {-4 + 0.5}) {};
  \node[qfdrel/S] at ({10 - 0.5}, {-4 + 0.5}) {};
  \node[qfdrel/M] at ({7 - 0.5}, {-5 + 0.5}) {};
  \node[qfdrel/S] at ({11 - 0.5}, {-5 + 0.5}) {};
  \node[qfdrel/M] at ({10 - 0.5}, {-6 + 0.5}) {};
  \node[qfdrel/S] at ({12 - 0.5}, {-6 + 0.5}) {};
  \node[font=\scriptsize] at (C-1-6) {$-$};
  \node[font=\scriptsize] at (C-3-5) {$-$};
  \node[font=\scriptsize] at (C-3-7) {$-$};
  \node[font=\scriptsize] at (C-3-8) {$+\!+$};
  \node[font=\scriptsize] at (C-3-9) {$+$};
  \node[font=\scriptsize] at (C-4-6) {$+$};
  \node[font=\scriptsize] at (C-4-11) {$-\!-$};
  \node[font=\scriptsize] at (C-4-12) {$-$};
  \node[font=\scriptsize] at (C-5-11) {$-$};
  \node[font=\scriptsize] at (C-7-12) {$-$};
  \node[font=\scriptsize] at (C-8-9) {$+$};
  \node[font=\scriptsize] at (C-10-12) {$-$};
  \foreach \r/\sone/\stwo/\sthree in {1/3/5/1, 2/4/4/0, 3/5/1/5, 4/3/5/5, 5/4/1/5, 6/5/0/0} {
    \pgfmathsetmacro{\xone}{\qfdNH + (\sone + 0.5)*\qfdCmpW/6}
    \pgfmathsetmacro{\xtwo}{\qfdNH + (\stwo + 0.5)*\qfdCmpW/6}
    \pgfmathsetmacro{\xthree}{\qfdNH + (\sthree + 0.5)*\qfdCmpW/6}
    \coordinate (p1-\r) at (\xone,   {-\r + 0.5});
    \coordinate (p2-\r) at (\xtwo,   {-\r + 0.5});
    \coordinate (p3-\r) at (\xthree, {-\r + 0.5});
  }
  \draw[qfdalt1ln] (p1-1) \foreach \r in {2,...,\qfdNW} { -- (p1-\r) };
  \draw[qfdalt2ln] (p2-1) \foreach \r in {2,...,\qfdNW} { -- (p2-\r) };
  \draw[qfdalt3ln] (p3-1) \foreach \r in {2,...,\qfdNW} { -- (p3-\r) };
  \foreach \r in {1,...,\qfdNW} {
    \node[qfdalt1mk] at (p1-\r) {};
    \node[qfdalt2mk] at (p2-\r) {};
    \node[qfdalt3mk] at (p3-\r) {};
  }
  \foreach \c/\tgt/\diff/\abs/\rel in {1/{$\le$10s}/1/90/8, 2/{60s}/1/38/4, 3/{$\ge$99\%}/3/117/11, 4/{$\pm$50+5\%}/4/162/15, 5/{$\pm$1C}/3/82/8, 6/{0}/1/102/10, 7/{0}/2/93/9, 8/{$\le$2min}/3/87/8, 9/{$\ge$30d}/3/93/9, 10/{USB}/3/81/8, 11/{$\le$120}/2/63/6, 12/{$\le$3wk}/3/54/5} {
    \node[font=\tiny] at ({\c - 0.5}, {-\qfdNW - 0.5}) {\tgt};
    \node[font=\scriptsize] at ({\c - 0.5}, {-\qfdNW - 1.5}) {\diff};
    \node[font=\scriptsize] at ({\c - 0.5}, {-\qfdNW - 2.5}) {\abs};
    \node[font=\scriptsize\bfseries] at ({\c - 0.5}, {-\qfdNW - 3.5}) {\rel};
  }
\end{qfdhouse}
\end{document}
```

---

## 1. Goals — the WHATs

| ID  | Goal                                                                                  | Weight | Source |
|-----|---------------------------------------------------------------------------------------|:------:|--------|
| G1  | Know at a glance when a room's air needs action (open a window, turn on the hood)     |   10   | The reason a **Monitor** exists |
| G2  | Trust the numbers: **Readings** close to a reference instrument                       |    8   | Sensor choice, **Calibration** |
| G3  | Keep every **Snapshot** at home: no third-party cloud, no subscription                |    8   | [ADR 0002](./docs/adr/0002-self-hosted-mqtt-json-snapshots.md) |
| G4  | A **Monitor** runs for weeks untouched and updates without being unplugged             |    7   | Mains power, OTA |
| G6  | Cost clearly less than a commercial monitor (AirLab: €239 for one, €219 each for three or more, 2026-11 Black Friday; €260 list price; power adapter sold separately) | 7 | AusAir product page, 2026-11-28 |
| G5  | Learn embedded Rust by building it; learning only part of it is fine                  |    6   | [ADR 0001](./docs/adr/0001-rust-std-on-esp-idf.md) |

## 2. Functions — the HOWs

| ID  | Function                                                                         | Dir | Target (v1)                        | Target (future)            |
|-----|----------------------------------------------------------------------------------|:---:|------------------------------------|----------------------------|
| **Signal** | | | | |
| F1  | Change the LED colour after a **Status** threshold is crossed                    |  ↓  | ≤ 10 s                             | ≤ 5 s                      |
| F2  | Publish a **Snapshot** at a fixed interval                                       |  →  | 60 s                               | configurable               |
| F3  | Deliver the expected **Snapshots** to the broker while Wi-Fi is up               |  ↑  | ≥ 99 % of minutes                  | ≥ 99.9 %                   |
| **Measure accurately** | | | | |
| F4  | CO₂ error against a reference (outdoor air ≈ 420 ppm, or another instrument)     |  ↓  | ≤ ±(50 ppm + 5 %) (SCD41 spec)     | same, held after 6 months  |
| F5  | Temperature / humidity error against a reference thermo-hygrometer, after offset |  ↓  | ≤ ±1 °C / ±5 %RH                   | ≤ ±0.5 °C                  |
| F6  | Untrusted **Readings** published (in **Warm-up**)                                |  ↓  | 0                                  | 0                          |
| **Stay at home** | | | | |
| F7  | Network destinations outside the owner's infrastructure (except NTP)             |  ↓  | 0                                  | 0                          |
| **Run unattended** | | | | |
| F8  | Time to resume publishing after a Wi-Fi or broker outage                         |  ↓  | ≤ 2 min after it ends              | ≤ 30 s                     |
| F9  | Days without manual intervention (no reset, no unplugging)                       |  ↑  | ≥ 30 days                          | ≥ 180 days                 |
| F10 | Update firmware without touching the **Monitor**, with automatic rollback        |  ↑  | USB only (OTA partitions in place) | OTA ≤ 5 min, rollback tested |
| **Cost little** | | | | |
| F11 | Parts cost of one **Monitor** (USB charger reused)                               |  ↓  | ≤ €120 (50 % of an AirLab)         | ≤ €100                     |
| **Learn** | | | | |
| F12 | Time to the first **Snapshot** received in `mosquitto_sub`                       |  ↓  | ≤ 3 weekends                       | —                          |

Left out on purpose: PM2.5 and VOC/NOx accuracy (no reference instrument available; the SEN55 spec is trusted), power draw (~1 W, about €2 a year), fan noise, and buffering **Snapshots** during an internet outage (deferred).

## 3. Competitive assessment

**Goal ratings** (0–5, perception):

| Goal | Airpo v1 (target) | AirLab | Do nothing |
|------|:-----------------:|:------:|:----------:|
| G1   |         3         |   5    |     1      |
| G2   |         4         |   4    |     0      |
| G3   |         5         |   1    |     5      |
| G4   |         3         |   5    |     5      |
| G6   |         4         |   1    |     5      |
| G5   |         5         |   0    |     0      |

**Function benchmarks:**

| Function | Airpo (target) | AirLab |
|----------|----------------|--------|
| F11      | ≤ €120         | €239 (€219 each for three or more), plus a power adapter |

**What this tells us:** the AirLab beats v1 on G1, the heaviest goal, because it has a screen and app alerts while v1 only has an LED. We accept the gap: the backend with **Alerts**, and later an e-paper screen, close it. No goal weight changed.

## 4. Cascade — Goals → Functions → How → Components

- **G1** Know at a glance when the air needs action  _W:10_
  - **F1** LED follows the **Status**  _↓ ≤ 10 s_
    - **How**: compute the **Status** on the **Monitor** every 5 s from the latest samples, with 5 % hysteresis
      - **Component**: `domain::status` (thresholds: CO₂ 800/1400 ppm, PM2.5 15/35 µg/m³, VOC 150/250, NOx 20/150)
      - **Component**: onboard WS2812 on GPIO8, driven through RMT
    - **How**: e-paper screen (deferred to v2, see T5)
  - **F2** Fixed **Snapshot** interval  _→ 60 s_
    - **How**: average each **Concentration** over the window, keep the latest value of each **Index**
      - **Component**: `domain::snapshot`, driven by `app::Monitor`
- **G2** Trust the numbers  _W:8_
  - **F4** CO₂ error  _↓ ≤ ±(50 ppm + 5 %)_
    - **How**: SCD41 with ASC on, BMP280 pressure fed to it, forced **Calibration** at 420 ppm through a **Command**
      - **Component**: SCD41, BMP280 on a shared I²C bus over Qwiic/STEMMA cables
  - **F5** Temperature / humidity error  _↓ ≤ ±1 °C / ±5 %RH_
    - **How**: SEN55 values with a temperature offset stored in NVS; sensors 10–15 cm away from the ESP32, the ESP32 mounted below them
      - **Component**: SEN55, `settings` module (NVS)
  - **F6** No untrusted **Readings**  _↓ 0_
    - **How**: leave a **Measurement** out of the **Snapshot** while it is in **Warm-up** (PM ~1 min, VOC/NOx ~1 h)
      - **Component**: `domain::snapshot`
- **G3** Keep **Snapshots** at home  _W:8_
  - **F7** No third-party destinations  _↓ 0_
    - **How**: MQTT over TLS to a self-hosted broker ([ADR 0002](./docs/adr/0002-self-hosted-mqtt-json-snapshots.md))
      - **Component**: Mosquitto on Coolify (`broker/`: compose, `mosquitto.conf`, per-client ACL)
      - **Component**: `mqtt` module (`EspMqttClient`, ISRG Root X1 bundled)
    - **How**: managed cloud broker (rejected, see T2)
- **G4** Runs for weeks untouched  _W:7_
  - **F3** Deliver expected **Snapshots**  _↑ ≥ 99 %_ and **F8** resume after an outage  _↓ ≤ 2 min_
    - **How**: Wi-Fi and MQTT auto-reconnect with backoff; `availability` published as the Last Will; Home Assistant discovery retained
      - **Component**: `mqtt` module, `wifi` module
  - **F9** ≥ 30 days without intervention
    - **How**: mains power over USB-C, always on; hardware watchdog
      - **Component**: ESP32-C6-DevKitC-1 N8, ESP-IDF task watchdog
  - **F10** Update without touching it
    - **How**: v1 flashes over USB, then OTA triggered by a **Command**, with ESP-IDF rollback
      - **Component**: partition table with two 3 MB app slots, from the first flash
      - **Component**: `justfile` recipes `flash <monitor>` and `ota <monitor>`
- **G6** Cost less  _W:7_
  - **F11** Parts ≤ €120
    - **How**: 9 of 10 **Measurements**, no formaldehyde sensor; onboard LED instead of a screen
- **G5** Learn embedded Rust  _W:6_
  - **F12** First **Snapshot** in ≤ 3 weekends
    - **How**: Rust `std` on ESP-IDF ([ADR 0001](./docs/adr/0001-rust-std-on-esp-idf.md)); own sensor drivers in `drivers/`, written test-first against a stub I²C bus (T10); secrets baked in at build time from `firmware/monitors/<monitor>.env`
      - **Component**: `firmware/` Cargo project

## 5. House — Goals × Functions

|          | F1 | F2 | F3  | F4  | F5 | F6  | F7 | F8 | F9 | F10 | F11 | F12 |
|----------|:--:|:--:|:---:|:---:|:--:|:---:|:--:|:--:|:--:|:---:|:---:|:---:|
| G1 (10)  |  9 |  3 |  3  |  9  |  1 |  3  |    |    |  3 |     |     |     |
| G2 (8)   |    |  1 |     |  9  |  9 |  9  |    |    |    |     |     |     |
| G3 (8)   |    |    |  3  |     |    |     |  9 |  3 |    |     |     |     |
| G4 (7)   |    |    |  9  |     |    |     |    |  9 |  9 |  9  |     |     |
| G6 (7)   |    |    |     |     |    |     |  3 |    |    |     |  9  |     |
| G5 (6)   |    |    |     |     |    |     |    |    |    |  3  |     |  9  |
| **Σ**    | 90 | 38 | 117 | 162 | 82 | 102 | 93 | 87 | 93 | 81  | 63  | 54  |
| **Rank** |  6 | 12 |  2  |  1  |  8 |  3  | 4= |  7 | 4= |  9  | 10  | 11  |

**Top engineering priorities (from importance):**

- **F4 (CO₂ accuracy) comes first, ahead of the LED itself.** CO₂ is the **Measurement** that most often sets the **Status**, so a wrong CO₂ value means a wrong LED. Effort goes to the SCD41: pressure compensation, ASC, forced **Calibration**, and keeping it away from heat.
- **F3 (reliable delivery) is second** and F8 (resume after an outage) seventh: a robust MQTT connection matters more than a v1 usually gets credit for.
- **F6 (Warm-up) is third:** little code, but it must be right.
- **F2 (interval) is last:** its exact value hardly matters.

## 6. Roof — Function × Function tradeoffs

`◎` strong reinforcement, `○` mild reinforcement, `×` mild conflict, `⊗` strong conflict.

|         | F1 | F2 | F3 | F4 | F5 | F6 | F7 | F8 | F9 | F10 | F11 | F12 |
|---------|:--:|:--:|:--:|:--:|:--:|:--:|:--:|:--:|:--:|:---:|:---:|:---:|
| **F1**  | —  |    |    |    |    | ×  |    |    |    |     |     |     |
| **F2**  |    | —  |    |    |    |    |    |    |    |     |     |     |
| **F3**  |    |    | —  |    | ×  |    | ×  | ◎  | ○  |     |     |     |
| **F4**  |    |    |    | —  |    | ○  |    |    |    |     | ⊗   | ×   |
| **F5**  |    |    |    |    | —  |    |    |    |    |     | ×   |     |
| **F6**  |    |    |    |    |    | —  |    |    |    |     |     |     |
| **F7**  |    |    |    |    |    |    | —  |    |    |     |     | ×   |
| **F8**  |    |    |    |    |    |    |    | —  | ○  |     |     |     |
| **F9**  |    |    |    |    |    |    |    |    | —  |     |     |     |
| **F10** |    |    |    |    |    |    |    |    |    | —   |     | ×   |
| **F11** |    |    |    |    |    |    |    |    |    |     | —   |     |
| **F12** |    |    |    |    |    |    |    |    |    |     |     | —   |

**Conflicts that actually shape the design:**

- **F4 ⊗ F11, CO₂ accuracy against cost.** The SCD41 is the most expensive part, and cheaper CO₂ sensors (SCD40, MH-Z19) are less accurate. Resolved in favour of F4, which ranks first in §5: we keep the SCD41 and save elsewhere (no formaldehyde sensor, onboard LED instead of a screen).
- **F3 × F5, always-on Wi-Fi against temperature accuracy.** The radio heats the board. Mitigated by placement (sensors 10–15 cm from the ESP32, which sits below them) and the temperature-offset **Calibration**.
- **F3 × F7, delivery against self-hosting.** A self-hosted broker is a single point of failure with no SLA. Accepted ([ADR 0002](./docs/adr/0002-self-hosted-mqtt-json-snapshots.md)); watched in §9.
- **F1 × F6, LED against Warm-up.** For about an hour after boot the VOC and NOx **Indices** don't count towards the **Status**, so the LED can show good while VOC is high. Accepted: a wrong LED is worse than a late one.
- **F12 × F4 / F7 / F10.** **Calibration**, TLS with a self-hosted broker, and OTA all delay the first **Snapshot**. OTA is deferred; TLS stays because G3 outweighs G5.
- **F3 ◎ F8, F3 ○ F9, F8 ○ F9.** The reconnect logic serves delivery, recovery and unattended running at once, which is why the `mqtt` and `wifi` modules rank high in §7.

## 7. Components & Function → Component map

| ID  | Component                                                        | ADR      |
|-----|------------------------------------------------------------------|----------|
| C1  | `domain` + `app` crates: Snapshot window, Status tracker, topics, the Monitor loop |          |
| C2  | SCD41 (CO₂)                                                      |          |
| C3  | SEN55 (PM, VOC/NOx Index, temperature, humidity)                 |          |
| C4  | BMP280 (pressure, CO₂ compensation)                              |          |
| C5  | `drivers` crate (SCD41, SEN55, BMP280, shared I²C bus), written by the owner |          |
| C6  | `mqtt` module (TLS, Last Will, Commands), written by the owner   | ADR-0002 |
| C7  | `wifi` module and SNTP clock                                     | ADR-0001 |
| C8  | Status LED (`led` module, onboard WS2812)                        |          |
| C9  | OTA: `ota` module, A/B partitions, rollback bootloader, `fw::flash` | ADR-0001 |
| C10 | Mosquitto on Coolify (`broker/`, TLS, per-client ACL)            | ADR-0002 |
| C11 | ESP32-C6-DevKitC-1 N8 on USB-C mains, task watchdog              |          |
| C12 | Placement and enclosure (cable distance, airflow)                |          |

Strengths 9/3/1; component Σ = Σ(function Σ from §5 × strength).

|          | C1   | C2   | C3   | C4  | C5   | C6   | C7   | C8  | C9  | C10  | C11  | C12  |
|----------|:----:|:----:|:----:|:---:|:----:|:----:|:----:|:---:|:---:|:----:|:----:|:----:|
| F1 (90)  |  9   |      |      |     |  3   |      |      |  9  |     |      |      |      |
| F2 (38)  |  9   |      |      |     |      |      |  3   |     |     |      |      |      |
| F3 (117) |      |      |      |     |      |  9   |  9   |     |     |  9   |      |      |
| F4 (162) |      |  9   |      |  3  |  9   |      |      |     |     |      |      |  3   |
| F5 (82)  |      |      |  9   |     |  3   |      |      |     |     |      |      |  9   |
| F6 (102) |  9   |      |      |     |  3   |      |      |     |     |      |      |      |
| F7 (93)  |      |      |      |     |      |  9   |      |     |     |  9   |      |      |
| F8 (87)  |      |      |      |     |      |  9   |  9   |     |     |  3   |      |      |
| F9 (93)  |      |      |      |     |      |  3   |  3   |     |     |      |  9   |      |
| F10 (81) |      |      |      |     |      |  3   |      |     |  9  |      |      |      |
| F11 (63) |      |  9   |  9   |  1  |      |      |      |     |     |      |  3   |  3   |
| F12 (54) |  3   |      |      |     |  9   |  9   |      |     |     |      |      |      |
| **Σ**    | 2232 | 2025 | 1305 | 549 | 2766 | 3681 | 2229 | 810 | 729 | 2151 | 1026 | 1413 |
| **Rank** |  3   |  6   |  8   | 12  |  2   |  1   |  4   | 10  | 11  |  5   |  9   |  7   |

**Where the engineering effort goes:** the two parts the owner writes, `mqtt` (C6) and `drivers` (C5), rank first and second. The learning slices sit on the highest-leverage code, which is good for G5 but makes F12 the schedule risk: review them closely. The `domain` and `app` crates (C1, rank 3), `wifi` (C7, rank 4) and the broker (C10, rank 5) follow; the first two are written, the broker is not deployed yet. Placement (C12, rank 7) outranks the SEN55 itself: a well-placed cheap layout beats a careless one. The LED (C8) and OTA (C9) matter little to the goals despite being visible; don't over-polish them.

## 8. Critical performance budget

| Rank | Function | Target | Watched on | If we miss it |
|------|----------|--------|------------|---------------|
| 1  | F4 CO₂ error      | ≤ ±(50 ppm + 5 %) | Monitor outdoors or at a wide-open window for 5 min reads 380–470 ppm; repeat monthly | Send the forced **Calibration** **Command** (420 ppm). If drift returns within a month, turn ASC off and calibrate by hand monthly |
| 2  | F3 delivery       | ≥ 99 % of minutes | `just sub` over 24 h: count **Snapshots** per Monitor (≥ 1426 of 1440) | Check Wi-Fi RSSI and move the Monitor; then add local buffering (see tensions) |
| 3  | F6 Warm-up        | 0 untrusted **Readings** | `warm_up_leaves_measurements_out` test; serial log after power-on | Lengthen the Warm-up in `Measurement::warm_up_secs` |
| 4= | F7 third parties  | 0 | Firmware only dials `AIRPO_MQTT_URL` and NTP; router DNS log | Point SNTP at a self-hosted NTP server |
| 4= | F9 untouched      | ≥ 30 days | Retained `availability` stays `online`; uptime in the serial log | Task watchdog already reboots on a hang; add a nightly restart |
| 6  | F1 LED            | ≤ 10 s | Bench: breathe on the SCD41, stopwatch until the LED turns orange | Shorten the tick from 5 s to 2 s |
| 7  | F8 resume         | ≤ 2 min | Restart the Mosquitto container; time until the next **Snapshot** in `just sub` | Restart the Monitor after N failed reconnects |

## 9. Tradeoffs — Got / Paid / ADR

| ID  | Tradeoff | Got | Paid | ADR |
|-----|----------|-----|------|-----|
| T1  | Rust `std` on ESP-IDF over `no_std` | MQTT over TLS, SNTP, NVS and OTA with rollback ready to use | Heavy build: C toolchain, Python with `venv`, slow first build | ADR-0001 |
| T2  | Self-hosted Mosquitto over a managed broker or HTTP `POST` | Data at home, Home Assistant for free, **Monitor** decoupled from consumers | One more service to host; TLS and ACL setup; single point of failure | ADR-0002 |
| T3  | SCD41 + SEN55 over the cheaper SCD41 + PMS5003 set | VOC and NOx **Indices**, temperature compensation | About €30 more per **Monitor** | |
| T4  | No formaldehyde sensor | −€40 and no ageing electrochemical cell | 9 of 10 **Measurements** | |
| T5  | Onboard LED over a screen | Near-zero cost, no light in a bedroom at night | No numbers on the device: the G1 gap against the AirLab (§3) | |
| T6  | Mains power over battery | VOC/NOx baseline kept, no deep-sleep code | Not portable | |
| T7  | Secrets baked per **Monitor** over a provisioning portal | No portal to write | One image per **Monitor**; changing Wi-Fi means a USB reflash | |
| T8  | Legacy RMT driver for the LED | A known WS2812 recipe | Deprecated API, removed in ESP-IDF 6 | |
| T9  | 60 s averaged **Snapshot** over 10 s raw | Smooth PM, small history | Short spikes don't show in the history (the LED still reacts within 5 s) | |
| T10 | Own SCD41 / SEN55 / BMP280 drivers over the `scd4x` / `sen5x-rs` crates | Every protocol byte tested on the host; learning test-first without flashing; one shared-bus type (`SharedI2c`) | ~400 lines to maintain; bugs those crates already fixed must be found again | |
| T11 | Layered crates (`domain`, `hal`, `drivers`, `app`, `firmware`) over one firmware crate | The Monitor loop and the drivers are tested on the host with stubs | Five crates for a small device | |

### Tensions being watched (unresolved by design)

- **G1 gap against the AirLab.** The LED shows only the **Status**. **Trigger to revisit:** the backend with **Alerts** ships, or the LED proves too little in daily use → e-paper screen.
- **No buffering during an internet outage.** **Snapshots** taken while the broker is unreachable are lost. **Trigger to revisit:** F3 measured below 99 % over a week.
- **NOx thresholds are provisional.** **Trigger to revisit:** after 4 weeks of real **Readings**.
- **Warm-up hides VOC/NOx from the Status for an hour (F1 × F6).** **Trigger to revisit:** **Monitors** reboot often (OTA cadence, power cuts).
- **Legacy RMT goes away in ESP-IDF 6.** **Trigger to revisit:** bumping `ESP_IDF_VERSION` to 6.x.
- **Broker as single point of failure (F3 × F7).** **Trigger to revisit:** broker downtime shows up among F3 misses.

## 10. Inconsistencies spotted and fixed

- **The MQTT topic was `airpo/<monitor>/state`, but the glossary avoids "state".** Renamed to `airpo/<monitor name>/snapshot`.
- **"Calibration" meant both settling after power-on and correcting against a reference.** Split into **Warm-up** and **Calibration** in `CONTEXT.md`.
- **The glossary said a Snapshot holds one Reading per Measurement, yet Warm-up leaves some out.** Now "at most one".
- **`docs/BOM.md` listed an ESP32-DevKitC or ESP32-S3, against the ESP32-C6 decision.** BOM updated to the ESP32-C6-DevKitC-1 N8, with the I²C pins.
- **This design said secrets came from `cfg/<monitor>.toml` via `toml-cfg`; the scaffold uses `firmware/monitors/<monitor>.env`, as typewriter does.** Design updated.
- **The sensor crates were called "official" and the BMP280 was paired with the `bme280` crate.** They are community crates, and the BME280 is a different chip.

---

## How to keep this honest

- When a new ADR lands → add its components to §7 and re-score affected rows.
- When a bench test or a week of `just sub` returns numbers → update §3 benchmarks and §8 `Target` / `Watched on`.
- Goals change rarely; Functions change with each release; recompute §5 and §7 when either side changes.
- If a section becomes empty after edits, delete it.
