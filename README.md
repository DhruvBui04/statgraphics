<h1 align="center">Statgraphics - Statistical Analysis and DOE Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2ea44f?style=flat&labelColor=1f2328" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0a7ea4?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><i>Statgraphics - statistical analysis software, ANOVA, control charts, design of experiments</i></p>

<p align="center"><img src="./assets/cover.png" alt="Statgraphics on Windows, reference page banner" width="100%"></p>

<h2 align="center">📀 Download for Windows 10/11</h2>

<p align="center">
  <a href="https://dhruvbui04.github.io/statgraphics/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Statgraphics

Statgraphics is a Windows desktop statistics package from Statgraphics Technologies, Inc., aimed at quality engineers and research analysts. It bundles ANOVA, regression, control charts, and design of experiments behind a menu and dialog interface, with StatGallery output for reports.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | 1.6 GHz dual-core | 2.5 GHz quad-core or faster |
| RAM | 4 GB | 8 GB or more |
| Display | 1280 x 800 | 1920 x 1080 or higher |
| Storage | 1 GB free space | 2 GB free space, SSD |
| Data import | StatFolio and Excel files | StatFolio, Excel, CSV, and ODBC sources |

## Recipes

### Recipe 1: Run a one-way ANOVA on grouped measurements

Compare means across three or more groups from a single measurement column.

1. Load your datasheet, then choose **Compare > Analysis of Variance > One-Way ANOVA**.
2. In the dialog, place the measurement column in **Dependent Variable** and the group column in **Factor**.
3. Open the **Multiple Range Tests** tab and pick Tukey HSD for pairwise comparisons.
4. Click **OK** to view the ANOVA table, means plot, and the StatFolio output.
​
**Gotcha:** A factor column read as numeric (codes like 1, 2, 3) still works, but verify it is not being treated as continuous in the summary.

### Recipe 2: Build an X-bar and R control chart

Monitor a process mean and variation from subgroup samples over time.

1. Choose **Control Charts > Variables Charts for Subgroups > X-bar and R**.
2. Set **Sample** to the subgroup ID column and **Data** to the measurement column.
3. In **Options**, confirm the subgroup size or let Statgraphics infer it from repeated sample codes.
4. Click **OK** to see the chart pair, center lines, and Western Electric rule violations.

**Gotcha:** Unequal subgroup sizes trigger a warning and a variable-limit chart, so fix the sample column before rerunning.

### Recipe 3: Fit and diagnose a multiple regression model

Model one response against several predictors and check residual assumptions.

1. Open **Relate > Multiple Factors > Multiple Regression**.
2. Assign the response to **Dependent Variable** and the predictors to **Independent Variables**.
3. Check **Residual Plots** in the analysis options so normality and fits are reported.
4. Review the coefficients table, p-values, VIF values, and residual plots in the StatGallery.

**Gotcha:** Categorical predictors must be declared as factors in the datasheet, otherwise they are fitted as numeric codes.

### Recipe 4: Create a two-level fractional factorial design

Screen several factors for effects without running a full factorial.

1. Choose **DOE > Create Design > Two-Level Factorial**.
2. Enter the factor names and low and high levels, then set the design resolution.
3. Select the number of runs and whether center points are included.
4. Click **OK** to generate the design worksheet, ready for response entry.

**Gotcha:** Resolution III designs confound main effects with two-factor interactions, so pick resolution IV or higher when interactions matter.

### Recipe 5: Build a Pareto chart of defect counts

Rank defect categories and locate the vital few contributors.

1. Choose **Describe > Categorical Data > Pareto Chart**.
2. Put the defect category column in **Categories** and the count column in **Counts**.
3. Set a cumulative percentage line and bar ordering in the chart options.
4. Click **OK** and save the chart into the StatFolio for the report.

**Gotcha:** If your data is one row per defect rather than pre-counted, leave **Counts** blank and let Statgraphics tally frequencies.

### Recipe 6: Export a StatFolio analysis to Excel

Hand off a finished analysis to colleagues who work in spreadsheets.

1. Open the saved StatFolio containing the analysis you want to share.
2. Right-click the output pane and choose **Save As** or use **File > Save As**.
3. Pick the Excel workbook format and select which tables and charts to include.
4. Confirm the destination folder, then open the workbook to verify sheet names.

**Gotcha:** Charts export as images in some formats, so use the native StatFolio if recipients need to re-edit the analysis.

## FAQ

### Can Statgraphics read data directly from a database?

Yes. The Open Database command connects through ODBC, letting you pull query results into a datasheet without a manual CSV step.

### Does Statgraphics support Gage R&R studies?

Yes. The Measurement Systems Analysis menu includes Gage R&R and related studies for assessing repeatability and reproducibility.
​
### Which file extension holds a saved analysis?

StatFolios use the .sgp extension and store the datasheet plus the analysis output, so reopening one restores both.

### Can I script repetitive analyses instead of clicking dialogs?
​
Statgraphics ships with a command language and StatBeans, so routine runs can be automated from the command window or an external script.

## Notes

Statgraphics and StatFolio are trademarks of Statgraphics Technologies, Inc. Figures, dialog names, and menu paths reflect current Windows releases and may shift between versions; confirm against the vendor documentation for your build.

<!-- m:56dbd850b3 -->
