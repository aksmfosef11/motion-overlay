# Motion Overlay Build Script
# Usage: .\build.ps1 [docker|local]

param(
    [string]$BuildType = "docker"
)

$ErrorActionPreference = "Stop"

function Write-Header($text) {
    Write-Host "`n========================================" -ForegroundColor Cyan
    Write-Host " $text" -ForegroundColor Cyan
    Write-Host "========================================`n" -ForegroundColor Cyan
}

if ($BuildType -eq "docker") {
    Write-Header "Building with Docker"
    
    # Check if Docker is running
    try {
        docker info | Out-Null
    } catch {
        Write-Host "Error: Docker is not running. Please start Docker Desktop." -ForegroundColor Red
        exit 1
    }
    
    # Build using docker-compose
    Write-Host "Building Docker image and compiling..." -ForegroundColor Yellow
    docker-compose run --rm release
    
    # Check if build succeeded
    $exePath = "target\x86_64-pc-windows-gnu\release\motion-overlay.exe"
    if (Test-Path $exePath) {
        Write-Host "`nBuild successful!" -ForegroundColor Green
        Write-Host "Output: $exePath" -ForegroundColor Green
        
        # Get file size
        $size = (Get-Item $exePath).Length / 1MB
        Write-Host "Size: $([math]::Round($size, 2)) MB" -ForegroundColor Gray
    } else {
        Write-Host "Build failed. Check the output above for errors." -ForegroundColor Red
        exit 1
    }
    
} elseif ($BuildType -eq "local") {
    Write-Header "Building Locally"
    
    # Check if Rust is installed
    try {
        rustc --version | Out-Null
    } catch {
        Write-Host "Error: Rust is not installed. Please install from https://rustup.rs/" -ForegroundColor Red
        exit 1
    }
    
    # Build in release mode
    Write-Host "Compiling in release mode..." -ForegroundColor Yellow
    cargo build --release
    
    $exePath = "target\release\motion-overlay.exe"
    if (Test-Path $exePath) {
        Write-Host "`nBuild successful!" -ForegroundColor Green
        Write-Host "Output: $exePath" -ForegroundColor Green
        
        $size = (Get-Item $exePath).Length / 1MB
        Write-Host "Size: $([math]::Round($size, 2)) MB" -ForegroundColor Gray
    } else {
        Write-Host "Build failed." -ForegroundColor Red
        exit 1
    }
    
} else {
    Write-Host "Usage: .\build.ps1 [docker|local]" -ForegroundColor Yellow
    Write-Host "  docker - Build using Docker (cross-compilation)"
    Write-Host "  local  - Build locally with installed Rust toolchain"
}
