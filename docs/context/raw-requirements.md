# Raw Project Requirements

> Immutable archive of raw, unstructured project requirements captured during Phase 2 (`/agentic-context`).
> Append new timestamped sections below; never delete or overwrite prior entries.

<!-- Example:
## Raw Input — YYYY-MM-DD HH:MM UTC

Paste or write your raw project vision, problems, features, preferred stack, and constraints here...
-->


## Raw Input — 2026-12-27 14:21 UTC

> Source: `DRAFT.md` + attached visual reference preserved at `docs/design/references/fliqlo-reference.jpg` (Fliqlo split-flap clock screensaver reference across desktop, tablet, and portrait mobile displays).

# PROJECT REQUIREMENTS: PlokPlok — Open-Source Cross-Platform Clock Screensaver

## BRAND IDENTITY

**Software Brand Name:** PlokPlok

**Description:** An open-source, lightweight, cross-platform clock screensaver built with Rust, featuring customizable clock designs and themes for Windows, Linux, and macOS.

## 1. Project Overview

I want to develop an open-source clock screensaver application called **PlokPlok**, compatible with Windows 10, Windows 11, Linux, and macOS.

Compatibility with older versions of these operating systems should also be prioritized whenever technically possible. The goal is to make the application accessible even to users with older computers and hardware.

The project must be open source, allowing other developers to contribute, improve the codebase, and introduce new features.

Use **Fliqlo** as the primary design and functionality reference. I will attach a reference image to demonstrate the visual appearance I want to achieve.

However, unlike Fliqlo, which primarily offers a single clock design, PlokPlok should provide multiple clock variants and skins that users can select through a graphical user interface (GUI).

### Clock Variants and Customization

The application should provide several clock styles, including:

- **Classic Dark:** A traditional black flip-clock design that closely resembles Fliqlo.
- **Light Edition:** A white or light-themed version of the classic clock.
- **Additional Clock Skins:** Multiple alternative clock designs and visual styles that users can choose from.

The goal is to offer a collection of clock designs rather than limiting users to a single appearance.

### Screensaver Experience

PlokPlok should function as a desktop screensaver that users must install on their operating systems.

Users should be able to:

1. Install the application on their computer.
2. Open its management interface.
3. Browse and select their preferred clock variant or skin.
4. Preview the selected clock before applying it.
5. Save and apply their selected design as the active screensaver.

A preview feature is essential. Users must be able to see how their selected screensaver looks before saving and applying their configuration.

The overall experience should remain similar to Fliqlo, but with more customization options and an open-source development model.

---

## 2. Technology Stack and Performance Requirements

**Use PURE RUST only.**

The primary objective is to build a lightweight, highly optimized, and memory-efficient desktop application.

### Technical Requirements

- Use Rust as the primary and exclusive programming language.
- Prioritize lightweight dependencies and avoid unnecessary libraries.
- Optimize CPU and memory consumption.
- Ensure the application has a minimal memory footprint, especially while the screensaver is running.
- Avoid unnecessary background processes and resource-intensive operations.
- Do not use WebView-based technologies or web-based UI frameworks.
- Build the application using native or Rust-compatible GUI and rendering technologies.

### UI Requirements

Although performance and optimization are the highest priorities, the application must still maintain a clean, polished, and modern user interface.

The management interface should be:

- Minimalist and straightforward.
- Small and compact, without unnecessarily large windows.
- Easy to navigate, even for non-technical users.
- Focused primarily on selecting clock variants, customizing appearance, previewing, and applying the screensaver.

The application does not require a complex management dashboard. Its primary purpose is to let users easily choose and configure their preferred screensaver.

**Important:** Do not sacrifice UI quality simply to achieve a lightweight application. Find the right balance between performance, maintainability, and visual quality without introducing WebView dependencies.

---

## 3. Branding and Logo Design

Create a high-quality, professional logo specifically for PlokPlok.

The logo must be visually appropriate for a clock screensaver application and should establish a recognizable identity for the project.

### Logo Requirements

- Generate a professional, high-quality logo that represents the application's purpose and identity.
- Use a clean, modern, and recognizable design.
- Ensure the logo is suitable for use as the application's official brand identity.
- Use the generated logo consistently throughout the application and its distribution materials.
- Make sure the logo looks good at different sizes and resolutions.
- Prepare appropriate icon assets for supported operating systems.

### Application Icon and Installer Branding

The generated logo must be used as PlokPlok's official application icon.

Ensure that the branding is visible across the entire installation and application experience.

Specifically:

1. The installed application must display its official logo and not a generic operating system icon.
2. The desktop shortcut must use the official application icon.
3. The application window and taskbar or dock entry must display the official icon.
4. The installer must also display the official logo.
5. The application icon should be visible even before installation is completed, rather than displaying a generic Windows or operating system icon.
6. Ensure that the appropriate icon formats and resolutions are generated for Windows, Linux, and macOS.

**Important:** Pay particular attention to installer branding. Some applications display their official icons only after installation, while the installer itself still uses a generic operating system icon. Avoid this. The official branding must be visible from the beginning of the installation process.

The generated logo should become PlokPlok's official visual identity and be consistently used throughout the system.

---

## 4. Codebase Architecture and Engineering Standards

Follow Rust community standards and established software engineering best practices throughout the project.

The codebase must be:

- Readable and easy to understand.
- Modular and properly organized.
- Maintainable and scalable.
- Efficient without unnecessary abstractions.
- Reusable wherever appropriate.
- Consistent with idiomatic Rust conventions.

### Development Guidelines

1. Follow idiomatic Rust practices and established conventions.
2. Use appropriate modular architecture and separation of concerns.
3. Keep functions and modules focused on their responsibilities.
4. Reuse common functionality instead of duplicating implementations.
5. Avoid unnecessary dependencies and overengineering.
6. Apply appropriate error handling and resource management.
7. Ensure the code is easy for other developers to understand, review, and contribute to.
8. Prioritize simplicity without compromising engineering quality.

Follow the principle of **less is more**. Build only the abstractions and infrastructure that provide actual value to the project.

The final implementation should be well-engineered, production-quality software rather than a quick prototype.

---

## 5. Git Version Control, Branch Protection, and CI/CD

Establish a proper Git workflow that protects the stability of the project and allows external developers to contribute safely.

### Branching Strategy

Use the following primary branches:

**`main`**
- Must always contain stable, production-ready code.
- Direct pushes should be restricted.
- Changes must go through pull requests.
- Only reviewed and approved changes should be merged.

**`development`**
- Serves as the primary integration branch.
- Used for ongoing development, experimentation, and integrating completed features.
- Changes should be tested before being considered for production.

**Feature Branches**

Follow this naming convention:

- `feature/feat-name` — For new features and enhancements.
- `fix/fix-name` — For bug fixes and corrections.

Use descriptive and meaningful branch names.

### Pull Request Workflow

Implement a pull-request-based contribution process.

The expected workflow is:

1. A developer creates a feature or fix branch.
2. The developer implements the changes.
3. The developer opens a pull request targeting the appropriate integration branch.
4. Automated CI checks and tests run.
5. I manually review and test the proposed changes.
6. I decide whether to approve or reject the pull request.
7. Only approved changes can be merged into the protected branch.

**Important:** Passing CI/CD checks does not automatically mean a pull request is approved for merging.

I want to personally test and review proposed changes before approving them. Automated checks should help maintain code quality, but final merge approval must remain under my control.

### CI/CD Automation

Set up automated workflows using an appropriate CI/CD platform, preferably GitHub Actions.

Include automated checks such as:

- Rust formatting checks using `cargo fmt`.
- Static analysis and linting using `cargo clippy`.
- Compilation checks.
- Automated unit tests.
- Integration tests where applicable.
- Cross-platform build verification for Windows, Linux, and macOS.

Ensure that pull requests cannot be merged into protected branches unless the required automated checks pass and the necessary human approvals are provided.

### Releases and Versioning

Implement a structured release management strategy using **Semantic Versioning (SemVer)**.

Follow the standard version format:

`MAJOR.MINOR.PATCH`

Use meaningful Git tags and release notes.

Recommended release practices:

- Use development and release preparation workflows before production releases.
- Create version tags for stable releases.
- Maintain clear release notes documenting new features, improvements, and bug fixes.
- Provide downloadable binaries and installers for supported operating systems.
- Maintain a clear distinction between stable releases and development builds.

Use an appropriate release branching and tagging strategy that keeps the release process organized and predictable.

---

## 6. Documentation, Installation Website, and Final Deliverables

**This is a mandatory final development requirement, not an optional enhancement.**

Once the application is sufficiently implemented, create comprehensive project documentation and a dedicated website for distributing PlokPlok.

### A. Comprehensive README

Create a professional and comprehensive `README.md` containing the following sections:

1. Project overview and introduction.
2. Main features and capabilities.
3. Screenshots or mockups of the application.
4. Screensaver design previews showing the available clock variants.
5. Technology stack and architecture overview.
6. Project structure.
7. Installation instructions.
8. Usage instructions and configuration guide.
9. Development environment setup.
10. Instructions for building the application from source.
11. Testing instructions.
12. Contribution guidelines for external developers.
13. Git branching and pull request workflow.
14. Release and versioning information.
15. Supported operating systems and compatibility information.
16. License and open-source information.

The README should provide enough information for both regular users and developers who want to contribute to the project.

### B. Application Mockups and Visual Documentation

Include visual references demonstrating the expected appearance of the software.

At minimum, provide mockups or screenshots of:

- The main application interface.
- The clock variant selection screen.
- The dark clock screensaver.
- The light clock screensaver.
- Other available clock skins.
- The screensaver preview experience.
- The official PlokPlok application logo and branding.

These visuals should help users understand the application before installing it.

### C. Dedicated Installation Website

Build a dedicated website where non-technical users can easily discover and download PlokPlok without having to navigate directly through GitHub.

The website should include:

- Project introduction and overview.
- Application screenshots and visual previews.
- Available clock variants and skins.
- Key features and supported operating systems.
- Download links for Windows, Linux, and macOS.
- Installation instructions for each supported platform.
- Links to the GitHub repository.
- Links to contribution guidelines and documentation.
- Latest stable release information.
- Consistent use of the application's official branding and logo.

The website should be clean, modern, responsive, and easy to navigate.

The primary goal is to make downloading and installing the application straightforward, especially for users who are unfamiliar with GitHub or software development.

GitHub should remain available as an alternative distribution channel for developers and advanced users.

### D. Distribution

Provide appropriate installation packages or binaries for each supported operating system.

Prioritize convenient installation methods so users do not need to compile the source code themselves.

Ensure that:

- The installer displays the official PlokPlok logo.
- The installed application uses the correct application icon.
- Desktop shortcuts use the official branding.
- The installation experience is straightforward.
- The download website and GitHub releases remain synchronized with the latest stable application version.

---

## Final Development Objective

The goal is to create **PlokPlok**, a lightweight, optimized, cross-platform, open-source clock screensaver inspired by Fliqlo, but with multiple customizable clock variants, a polished native desktop experience, professional branding, and a developer-friendly contribution workflow.

Prioritize performance, memory efficiency, maintainability, and cross-platform compatibility throughout development.

The finished project must include:

1. The actual Rust-based desktop application.
2. Multiple clock variants and customizable skins.
3. A screensaver preview and configuration experience.
4. A professionally designed official PlokPlok logo and application branding.
5. Proper Git branching, branch protection, and CI/CD infrastructure.
6. Comprehensive project documentation.
7. Visual mockups and screenshots.
8. A dedicated download website for non-technical users.
9. Installers and distribution packages for supported operating systems.

**Do not consider the project complete until all these deliverables have been addressed.**
