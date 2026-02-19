# First commit

This project is ready for the first Git commit. Follow these steps in order.

---

## 1. Create the GitHub repository

1. Go to [github.com/new](https://github.com/new).
2. Set **Repository name** (e.g. `irixdb` or `IrixDB`).
3. Choose **Public** (or Private).
4. **Do not** add a README, .gitignore, or license — this project already has them.
5. Click **Create repository**.

GitHub will show you a “quick setup” page. You’ll use the repo URL in step 4 below (e.g. `https://github.com/your-username/irixdb.git`).

---

## 2. Generate `Cargo.lock`

From the **IrixDB** project folder (where `Cargo.toml` is), with Rust installed:

```bash
cargo build
```

This creates `Cargo.lock`. We commit it so builds are reproducible.

---

## 3. Initialize Git and make the first commit

```bash
git init
git add .
git status   # review; .irix/ and target/ should not be staged (.gitignore)
git commit -m "chore: initial IrixDB v1 bootstrap

- Rust workspace: irix (binary), irix-db (document store)
- CLI: init, dev, start, snapshot, restore
- HTTP API: CRUD on collections/documents, health, pagination
- WAL + snapshot/restore (see docs/STORAGE_DESIGN.md)
- Docs: architecture, project structure, crate selection, storage, extensibility"
```

---

## 4. Connect to GitHub and push

Replace `YOUR_USERNAME` and `YOUR_REPO` with your GitHub username and repo name (e.g. `irixdb`):

```bash
git branch -M main
git remote add origin https://github.com/YOUR_USERNAME/YOUR_REPO.git
git push -u origin main
```

If you use SSH:

```bash
git remote add origin git@github.com:YOUR_USERNAME/YOUR_REPO.git
git push -u origin main
```

After this, your code is on GitHub and you can open issues, add a description, or invite collaborators.
