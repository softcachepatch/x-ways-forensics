<h1 align="center">X Ways Forensics - Digital Forensics and Disk Image Analysis on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2ea44f?style=flat&labelColor=161b22" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-6f42c1?style=flat&labelColor=161b22" alt="Version 2026"></p>

<p align="center"><i>X Ways Forensics - disk imaging, evidence acquisition, forensic analysis, court-ready reporting</i></p>

<p align="center"><img src="./assets/cover.png" alt="X Ways Forensics on Windows, reference page banner" width="100%"></p>

<h2 align="center">🧰 Install Wizard for Windows</h2>

<p align="center">
  <a href="https://softcachepatch.github.io/x-ways-forensics/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About X Ways Forensics

X Ways Forensics is a Windows digital forensics suite by X-Ways Software Technology AG for acquiring and analyzing disk images, recovering deleted data, and producing reports suitable for court proceedings.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core x86-64 | Quad-core or higher |
| RAM | 4 GB | 16 GB or more |
| GPU or network | No dedicated GPU required | Gigabit Ethernet for network acquisition |
| Storage | 500 MB for installation | Separate evidence drive with free space exceeding image size |
| Product-specific | Administrator rights for raw device access | Write-blocker for physical disk acquisition |

## Recipes

### Recipe 1: Acquire a physical disk to a raw image

Capture a bit-for-bit copy of a drive before analysis.

1. Open **File > Create Disk Image** and select the source physical drive.
2. Choose the raw image format and destination folder on the evidence drive.
3. Enable hashing (MD5 and SHA-1) and confirm the write-blocker is in place.
4. Start the acquisition and wait for the completion dialog with hash values.

**Gotcha:** If the source is a live system drive, capture via a hardware write-blocker or the hash will not match a later verification pass.

### Recipe 2: Add an E01 evidence file to a case

Bring a segmented EnCase image into the active case for review.

1. Open **File > Open** and point to the first segment of the `.E01` set.
2. Let X Ways Forensics detect and mount all remaining segments automatically.
3. Verify the stored hash against the acquisition log in the image properties.
4. Browse the volume tree once the directory listing finishes.

**Gotcha:** Renaming or moving a single segment breaks the chain, so keep all `.E01`, `.E02` parts in the same folder.

### Recipe 3: Recover deleted files from an NTFS partition

Locate and export files removed from an NTFS volume.

1. Select the NTFS partition and open **Tools > Refine Volume Snapshot**.
2. Enable the deleted files option and run the scan.
3. Filter results by extension or timestamp in the directory browser.
4. Right-click selected files and choose **Recover/Copy** to the export folder.

**Gotcha:** Recovered fragments may be overwritten; check file size and integrity before treating an entry as valid evidence.

### Recipe 4: Carve files from unallocated space
​
Extract file signatures from free space where no directory entry survives.

1. Open **Tools > File Carving** on the target volume or image.
2. Select the file types to carve, such as JPEG, PDF, or DOCX.
3. Set output size limits and the destination folder.
4. Run the carve and review hits in the results pane.

**Gotcha:** Carving can produce false positives, so validate each recovered file with a preview or hash check.

### Recipe 5: Search an image for keywords across volumes

Run a text search over allocated and unallocated space for case terms.

1. Open **Search > Search in Volumes** and load a keyword list file.
2. Choose the volumes and whether to include unallocated space.
3. Select encoding (ASCII, Unicode) and start the search.
4. Open the hit list and jump to the context in the hex or text viewer.

**Gotcha:** Encoding mismatches miss Unicode text, so run a second pass with the correct code page when hits look sparse.

### Recipe 6: Generate a case report for court submission

Produce a documented report linking findings to evidence.

1. Tag the relevant files and artifacts during review.
2. Open **File > Create Report** and select the tagged items.
3. Add examiner name, case number, and findings narrative.
4. Export to PDF or HTML and attach hash records.

**Gotcha:** Reports reference paths inside the image, so re-verify hashes after any image conversion before exporting.

## FAQ

### Can X Ways Forensics mount an image as a read-only drive in Windows?

Yes. Through **Tools > Mount Drive** the image appears as a read-only drive letter, which lets other Windows tools inspect it without altering the source.

### Which image formats can X Ways Forensics read and write?

It reads raw, E01, AFF, VMDK, VHD, and several other formats, and writes raw and E01 among others.

### Does X Ways Forensics support live memory acquisition?

Memory capture is handled through the separate X-Ways Capture component, while the main application focuses on disk and file system analysis.

### Can multiple examiners work on the same case file?

The case file can be shared on a network location, but concurrent writes to a single case are not supported, so coordinate access between examiners.

## Notes
​
X Ways Forensics is a trademark of X-Ways Software Technology AG. Windows is a trademark of Microsoft Corporation. Feature names and menu paths follow the current release and may differ in older versions.

<!-- m:33fc8d1510 -->

