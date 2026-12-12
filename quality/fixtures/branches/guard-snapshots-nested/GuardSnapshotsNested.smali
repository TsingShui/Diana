.class public final LGuardSnapshotsNested;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static handler(II)I
    .locals 3
    sub-int/2addr p1, p0
    const/4 v0, 0x7
    :try_start_0
    invoke-static {v0, p0}, LGuardSnapshotsNested;->mark(II)I
    move-result v0
    const/16 v1, 0x8
    invoke-static {v1, v0}, LGuardSnapshotsNested;->mark(II)I
    move-result v0
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_1
    add-int/2addr v0, p0
    const/16 v1, 0x9
    const/4 v2, 0x3
    :try_start_1
    invoke-static {v1, v2}, LGuardSnapshotsNested;->mark(II)I
    move-result v1
    sub-int/2addr p0, v1
    if-ge p1, p0, :cond_0
    const/4 p1, 0x2
    invoke-static {p1, p0}, LGuardSnapshotsNested;->mark(II)I
    move-result p0
    goto :goto_0
    :cond_0
    const/4 p1, 0x1
    invoke-static {v2, p1}, LGuardSnapshotsNested;->mark(II)I
    move-result p1
    const/4 v1, 0x4
    invoke-static {v1, p1}, LGuardSnapshotsNested;->mark(II)I
    move-result p0
    :try_end_1
    .catch Ljava/lang/IllegalArgumentException; {:try_start_1 .. :try_end_1} :catch_0
    :goto_0
    return p0
    :catch_0
    move-exception p1
    move p1, p0
    move p0, v0
    goto :goto_1
    :catch_1
    move-exception p1
    move p1, p0
    :goto_1
    const/16 v0, 0xa
    sub-int/2addr p0, p1
    invoke-static {v0, p0}, LGuardSnapshotsNested;->mark(II)I
    move-result p0
    return p0
.end method

.method public static split(II)I
    .locals 4
    xor-int v0, p0, p1
    if-gt v0, p0, :cond_1
    if-eq v0, p1, :cond_1
    const/4 v1, 0x4
    const/4 v2, 0x3
    invoke-static {v1, v2}, LGuardSnapshotsNested;->mark(II)I
    move-result v1
    xor-int/2addr p0, v1
    if-lt p1, v2, :cond_0
    move v0, p1
    goto :goto_1
    :cond_0
    const/4 v1, 0x5
    invoke-static {v1, p1}, LGuardSnapshotsNested;->mark(II)I
    move-result v1
    add-int/2addr p1, v1
    goto :goto_0
    :cond_1
    if-gt p0, v0, :cond_2
    move p1, v0
    goto :goto_1
    :cond_2
    :goto_0
    move v3, v0
    move v0, p1
    move p1, v3
    :goto_1
    const/16 v1, 0xb
    invoke-static {v1, p1}, LGuardSnapshotsNested;->mark(II)I
    move-result v1
    const/4 v2, 0x1
    if-ne v1, v2, :cond_3
    const/16 v1, 0xc
    invoke-static {v1, p0}, LGuardSnapshotsNested;->mark(II)I
    move-result v1
    xor-int/2addr v0, v1
    :cond_3
    mul-int/lit8 p0, p0, 0x15
    mul-int/lit8 v0, v0, 0x2
    add-int/2addr p0, v0
    add-int/2addr p0, p1
    return p0
.end method

.method public static protectedPrefix(II)I
    .locals 5
    const/4 v0, 0x1
    invoke-static {v0, p1}, LGuardSnapshotsNested;->mark(II)I
    move-result v1
    const/4 v2, 0x0
    :goto_0
    const/4 v3, 0x3
    if-ge v2, v3, :cond_4
    const/16 v4, 0x8
    :try_start_0
    invoke-static {v4, p0}, LGuardSnapshotsNested;->mark(II)I
    move-result v4
    not-int v4, v4
    add-int/2addr v1, v4
    if-le p0, p1, :cond_0
    add-int/lit8 p1, p1, -0x1
    goto :goto_1
    :cond_0
    const/16 v4, 0x9
    invoke-static {v4, p1}, LGuardSnapshotsNested;->mark(II)I
    move-result v4
    xor-int/2addr p1, v4
    if-ge p1, v0, :cond_1
    goto :goto_2
    :cond_1
    const/16 v4, 0xb
    invoke-static {v4, v3}, LGuardSnapshotsNested;->mark(II)I
    move-result v4
    if-ne v4, p0, :cond_2
    if-lt p1, v0, :cond_3
    :cond_2
    const/16 v4, 0xc
    invoke-static {v4, v3}, LGuardSnapshotsNested;->mark(II)I
    move-result v3
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    xor-int/2addr v3, v0
    add-int/2addr v1, v3
    :cond_3
    :goto_1
    add-int/lit8 v2, v2, 0x1
    goto :goto_0
    :catch_0
    move-exception v0
    const/16 v0, 0xd
    invoke-static {v0, p1}, LGuardSnapshotsNested;->mark(II)I
    :cond_4
    :goto_2
    xor-int/2addr p0, v1
    sub-int/2addr p0, p1
    return p0
.end method
