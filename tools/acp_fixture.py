"""Create a local, short-lived TLS fixture in an AgentCore checkout. Requires OpenSSL 3."""
from pathlib import Path
import os
import shutil
import subprocess
import tempfile


def openssl(*args: str, cwd: Path) -> None:
    subprocess.run(["openssl", *args], cwd=cwd, check=True)


def main() -> None:
    tests = Path.cwd() / "apps/server/tests"
    if not (tests / "integration/product_cli/acp_windows.rs").is_file():
        raise SystemExit("Run this script from the AgentCore workspace to be tested.")
    dest = tests / "fixtures/acp-model"
    if dest.exists() or dest.is_symlink():
        raise SystemExit(f"Refusing to overwrite an existing fixture: {dest}")
    if not shutil.which("openssl"):
        raise SystemExit("Install OpenSSL 3 before preparing the ACP test fixture.")
    with tempfile.TemporaryDirectory(dir=dest.parent, prefix=".acp-tmp-") as temp:
        work = Path(temp)
        prepared = work / "ready"
        prepared.mkdir(mode=0o700)
        # Keep the temporary signing key outside the finished fixture.
        new_key = ["-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-noenc"]
        openssl("req", "-new", "-x509", *new_key, "-days", "31", "-sha256",
                "-subj", "/CN=CodeAgent local test CA", "-keyout", "ca.key",
                "-addext", "basicConstraints=critical,CA:TRUE,pathlen:0",
                "-addext", "keyUsage=critical,keyCertSign,cRLSign",
                "-out", "ready/authority.pem", cwd=work)
        openssl("req", "-new", *new_key, "-subj", "/CN=localhost",
                "-keyout", "server.key", "-out", "server.csr", cwd=work)
        (work / "extensions.cnf").write_text(
            "basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\n"
            "extendedKeyUsage=serverAuth\nsubjectAltName=IP:127.0.0.1,DNS:localhost\n",
            encoding="ascii")
        openssl("x509", "-req", "-in", "server.csr", "-CA", "ready/authority.pem",
                "-CAkey", "ca.key", "-CAcreateserial", "-days", "30", "-sha256",
                "-extfile", "extensions.cnf", "-out", "leaf.pem", cwd=work)
        openssl("verify", "-CAfile", "ready/authority.pem", "-purpose", "sslserver",
                "-verify_ip", "127.0.0.1", "leaf.pem", cwd=work)
        openssl("x509", "-in", "leaf.pem", "-outform", "DER",
                "-out", "ready/server.der", cwd=work)
        openssl("pkcs8", "-topk8", "-nocrypt", "-in", "server.key", "-outform", "DER",
                "-out", "ready/server-key.der", cwd=work)
        os.chmod(prepared / "server-key.der", 0o600)
        prepared.rename(dest)
    print("Created an ACP test fixture for loopback use only. Regenerate within 30 days.")


if __name__ == "__main__":
    main()
