# Detailed GitHub Repository and Submission Instructions

These instructions assume you are using Ubuntu WSL and already have a GitHub
account.

## 1. Verify the Assignment Before Uploading

Open Ubuntu WSL and enter the folder:

```bash
cd "$(wslpath 'C:\Users\Samar\Documents\HCR\week4-temperature-dashboard')"
pwd
ls
```

Run the checks:

```bash
cargo fmt --check
cargo check
cargo run
```

While the program runs:

1. Open `http://localhost:3003`.
2. Confirm the temperature updates once per second.
3. Confirm the terminal prints `LCD DISPLAY` lines.
4. Open `http://localhost:3003/api/temperature`.
5. Add all three required images to `screenshots/`.
6. Stop the program using `Ctrl+C`.

Check the screenshots:

```bash
ls -lh screenshots
```

## 2. Install and Configure Git

Check whether Git is installed:

```bash
git --version
```

If it is missing:

```bash
sudo apt update
sudo apt install -y git
```

Configure your identity using the email associated with GitHub:

```bash
git config --global user.name "Samarth Adatia"
git config --global user.email "YOUR_GITHUB_EMAIL"
git config --global --list
```

## 3. Create the Local Repository

Make sure `pwd` shows the Week 4 folder, then run:

```bash
git init
git branch -M main
git add .
git status
```

Before committing, confirm:

- `target/` is not listed.
- Source files, reports, and screenshots are listed.
- No passwords, tokens, or unrelated files are listed.

Commit:

```bash
git commit -m "Complete HCR Week 4 temperature dashboard assignment"
git status
git log --oneline
```

`git status` should report a clean working tree.

## 4. Create the Empty GitHub Repository

1. Open `https://github.com` and sign in.
2. Click **+**, then **New repository**.
3. Name it `week4-temperature-dashboard`.
4. Add the description:

   ```text
   HCR Week 4 temperature broker, LCD subscriber, endpoint, and dashboard.
   ```

5. Choose **Private** unless the course explicitly requires a public repository.
6. Do not add a README, `.gitignore`, or license.
7. Click **Create repository**.

## 5. Connect and Push

Replace `YOUR_GITHUB_USERNAME`:

```bash
git remote add origin https://github.com/YOUR_GITHUB_USERNAME/week4-temperature-dashboard.git
git remote -v
git push -u origin main
```

Complete GitHub's browser login when prompted. GitHub passwords cannot be used
directly for command-line pushes. If Git requests a token, use a GitHub
personal access token and never save it inside this repository.

## 6. Verify and Submit

Open:

```text
https://github.com/YOUR_GITHUB_USERNAME/week4-temperature-dashboard
```

Confirm GitHub displays:

- `README.md`
- `ASSIGNMENT_REPORT.md`
- `Cargo.toml`
- `Cargo.lock`
- `src/main.rs`
- `templates/dashboard.html`
- Three images inside `screenshots/`

Open the README and report. Confirm the screenshots render correctly.

Submit:

```text
Name: Samarth Adatia
School: IIT Kharagpur
Assignment: HCR Week 4
Repository: https://github.com/YOUR_GITHUB_USERNAME/week4-temperature-dashboard
```

## 7. Upload Later Fixes

```bash
git status
git add .
git commit -m "Update Week 4 assignment evidence"
git push
```

## Common Problems

### `remote origin already exists`

```bash
git remote -v
git remote set-url origin https://github.com/YOUR_GITHUB_USERNAME/week4-temperature-dashboard.git
```

### `src refspec main does not match any`

```bash
git add .
git commit -m "Complete HCR Week 4 temperature dashboard assignment"
git branch -M main
git push -u origin main
```

### Push Authentication Fails

Sign in through the browser prompt or use a GitHub personal access token. Do
not place credentials inside project files.

