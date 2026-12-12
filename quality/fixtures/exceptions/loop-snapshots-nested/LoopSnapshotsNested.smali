.class public final LLoopSnapshotsNested;
.super Ljava/lang/Object;

.method static native mark(II)I
.end method

.method public static late(II)I
    .locals 6
    const/4 v0, 0x0
    move v2, p0
    move v1, v0
    :goto_0
    const/4 v3, 0x3
    if-ge v1, v3, :cond_2
    const/4 p1, -0x1
    if-gt p1, p0, :cond_0
    add-int/lit8 p1, v2, 0x0
    goto :goto_2
    :cond_0
    const/16 v4, 0xb
    :try_start_0
    invoke-static {v4, p0}, LLoopSnapshotsNested;->mark(II)I
    move-result v4
    if-gt v2, v3, :cond_1
    const/16 v3, 0xc
    invoke-static {v3, p0}, LLoopSnapshotsNested;->mark(II)I
    move-result p1
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    goto :goto_1
    :cond_1
    move p1, v0
    :goto_1
    sub-int/2addr v4, p1
    move p1, v2
    move v2, v4
    goto :goto_2
    :catch_0
    move-exception v3
    const/4 v3, 0x5
    invoke-static {v3, p1}, LLoopSnapshotsNested;->mark(II)I
    move-result p1
    sub-int p1, v2, p1
    move v5, v2
    move v2, p1
    move p1, v5
    :goto_2
    const/4 v3, 0x6
    invoke-static {v3, p0}, LLoopSnapshotsNested;->mark(II)I
    move-result v3
    sub-int/2addr v2, v3
    add-int/lit8 v1, v1, 0x1
    move v5, v2
    move v2, p1
    move p1, v5
    goto :goto_0
    :cond_2
    mul-int/lit8 v2, v2, 0x15
    mul-int/lit8 p1, p1, 0x2
    add-int/2addr v2, p1
    add-int/2addr v2, p0
    return v2
.end method

.method public static carried(II)I
    .locals 4
    const/4 v0, 0x0
    move v1, p0
    :goto_0
    const/4 v2, 0x3
    if-ge v0, v2, :cond_2
    if-ltz p0, :cond_0
    add-int p1, v1, v0
    goto :goto_2
    :cond_0
    const/4 p1, 0x4
    :try_start_0
    invoke-static {p1, p0}, LLoopSnapshotsNested;->mark(II)I
    move-result p1
    :try_end_0
    .catch Ljava/lang/IllegalArgumentException; {:try_start_0 .. :try_end_0} :catch_0
    goto :goto_1
    :catch_0
    move-exception p1
    const/4 p1, 0x5
    invoke-static {p1, v1}, LLoopSnapshotsNested;->mark(II)I
    move-result p1
    xor-int/2addr p1, v1
    :goto_1
    move v3, v1
    move v1, p1
    move p1, v3
    :goto_2
    const/4 v2, 0x6
    invoke-static {v2, p1}, LLoopSnapshotsNested;->mark(II)I
    move-result v2
    sub-int/2addr v1, v2
    const/4 v2, 0x1
    if-ne v0, v2, :cond_1
    const/4 v2, -0x1
    if-ne p0, v2, :cond_1
    move v3, v1
    move v1, p1
    move p1, v3
    goto :goto_3
    :cond_1
    add-int/lit8 v0, v0, 0x1
    move v3, v1
    move v1, p1
    move p1, v3
    goto :goto_0
    :cond_2
    :goto_3
    mul-int/lit8 v1, v1, 0x15
    mul-int/lit8 p1, p1, 0x2
    add-int/2addr v1, p1
    add-int/2addr v1, p0
    return v1
.end method
