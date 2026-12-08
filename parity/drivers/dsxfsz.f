      PROGRAM DSXFDR
C     Auto-generated bit-exact parity driver for DSXFSZ (Rusty Etch).
      INTEGER CMN_DBM(2048)
      COMMON /DBM/ CMN_DBM
      INTEGER CMN_DSDEVC(2048)
      COMMON /DSDEVC/ CMN_DSDEVC
      INTEGER CMN_DSIO(2048)
      COMMON /DSIO/ CMN_DSIO
      INTEGER CMN_DSNAME(2048)
      COMMON /DSNAME/ CMN_DSNAME
      INTEGER CMN_FCB(2048)
      COMMON /FCB/ CMN_FCB
      INTEGER CMN_GINOX(2048)
      COMMON /GINOX/ CMN_GINOX
      INTEGER CMN_XFIAT(2048)
      COMMON /XFIAT/ CMN_XFIAT
      INTEGER CMN_XFIST(2048)
      COMMON /XFIST/ CMN_XFIST
      INTEGER CMN_ZZZZZZ(2048)
      COMMON /ZZZZZZ/ CMN_ZZZZZZ
      INTEGER IDX_K, RET_ALT
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_DBM(IDX_K) = 0
  101 CONTINUE
      CMN_DBM(1) = 2
      CMN_DBM(2) = 3
      CMN_DBM(3) = 4
      CMN_DBM(4) = 1
      CMN_DBM(5) = 2
      CMN_DBM(6) = 3
      CMN_DBM(7) = 4
      CMN_DBM(8) = 1
      CMN_DBM(9) = 2
      CMN_DBM(10) = 3
      CMN_DBM(11) = 4
      CMN_DBM(12) = 1
      CMN_DBM(13) = 2
      CMN_DBM(14) = 3
      CMN_DBM(15) = 4
      CMN_DBM(16) = 1
      DO 102 IDX_K = 1, 2048
         CMN_DSDEVC(IDX_K) = 0
  102 CONTINUE
      CMN_DSDEVC(1) = 2
      CMN_DSDEVC(2) = 3
      CMN_DSDEVC(3) = 4
      CMN_DSDEVC(4) = 1
      CMN_DSDEVC(5) = 2
      CMN_DSDEVC(6) = 3
      CMN_DSDEVC(7) = 4
      CMN_DSDEVC(8) = 1
      CMN_DSDEVC(9) = 2
      CMN_DSDEVC(10) = 3
      CMN_DSDEVC(11) = 4
      CMN_DSDEVC(12) = 1
      CMN_DSDEVC(13) = 2
      CMN_DSDEVC(14) = 3
      CMN_DSDEVC(15) = 4
      CMN_DSDEVC(16) = 1
      DO 103 IDX_K = 1, 2048
         CMN_DSIO(IDX_K) = 0
  103 CONTINUE
      CMN_DSIO(1) = 2
      CMN_DSIO(2) = 3
      CMN_DSIO(3) = 4
      CMN_DSIO(4) = 1
      CMN_DSIO(5) = 2
      CMN_DSIO(6) = 3
      CMN_DSIO(7) = 4
      CMN_DSIO(8) = 1
      CMN_DSIO(9) = 2
      CMN_DSIO(10) = 3
      CMN_DSIO(11) = 4
      CMN_DSIO(12) = 1
      CMN_DSIO(13) = 2
      CMN_DSIO(14) = 3
      CMN_DSIO(15) = 4
      CMN_DSIO(16) = 1
      DO 104 IDX_K = 1, 2048
         CMN_DSNAME(IDX_K) = 0
  104 CONTINUE
      CMN_DSNAME(1) = 2
      CMN_DSNAME(2) = 3
      CMN_DSNAME(3) = 4
      CMN_DSNAME(4) = 1
      CMN_DSNAME(5) = 2
      CMN_DSNAME(6) = 3
      CMN_DSNAME(7) = 4
      CMN_DSNAME(8) = 1
      CMN_DSNAME(9) = 2
      CMN_DSNAME(10) = 3
      CMN_DSNAME(11) = 4
      CMN_DSNAME(12) = 1
      CMN_DSNAME(13) = 2
      CMN_DSNAME(14) = 3
      CMN_DSNAME(15) = 4
      CMN_DSNAME(16) = 1
      DO 105 IDX_K = 1, 2048
         CMN_FCB(IDX_K) = 0
  105 CONTINUE
      CMN_FCB(1) = 2
      CMN_FCB(2) = 3
      CMN_FCB(3) = 4
      CMN_FCB(4) = 1
      CMN_FCB(5) = 2
      CMN_FCB(6) = 3
      CMN_FCB(7) = 4
      CMN_FCB(8) = 1
      CMN_FCB(9) = 2
      CMN_FCB(10) = 3
      CMN_FCB(11) = 4
      CMN_FCB(12) = 1
      CMN_FCB(13) = 2
      CMN_FCB(14) = 3
      CMN_FCB(15) = 4
      CMN_FCB(16) = 1
      DO 106 IDX_K = 1, 2048
         CMN_GINOX(IDX_K) = 0
  106 CONTINUE
      CMN_GINOX(1) = 2
      CMN_GINOX(2) = 3
      CMN_GINOX(3) = 4
      CMN_GINOX(4) = 1
      CMN_GINOX(5) = 2
      CMN_GINOX(6) = 3
      CMN_GINOX(7) = 4
      CMN_GINOX(8) = 1
      CMN_GINOX(9) = 2
      CMN_GINOX(10) = 3
      CMN_GINOX(11) = 4
      CMN_GINOX(12) = 1
      CMN_GINOX(13) = 2
      CMN_GINOX(14) = 3
      CMN_GINOX(15) = 4
      CMN_GINOX(16) = 1
      DO 107 IDX_K = 1, 2048
         CMN_XFIAT(IDX_K) = 0
  107 CONTINUE
      CMN_XFIAT(7) = 1128354629
      CMN_XFIAT(8) = 538976288
      DO 108 IDX_K = 1, 2048
         CMN_XFIST(IDX_K) = 0
  108 CONTINUE
      CMN_XFIST(2) = 3
      CMN_XFIST(3) = 1
      CMN_XFIST(4) = 5
      CMN_XFIST(5) = 0
      CMN_XFIST(6) = 0
      CMN_XFIST(7) = -2
      CMN_XFIST(8) = -3
      DO 109 IDX_K = 1, 2048
         CMN_ZZZZZZ(IDX_K) = 0
  109 CONTINUE
      CMN_ZZZZZZ(1) = 2
      CMN_ZZZZZZ(2) = 3
      CMN_ZZZZZZ(3) = 4
      CMN_ZZZZZZ(4) = 1
      CMN_ZZZZZZ(5) = 2
      CMN_ZZZZZZ(6) = 3
      CMN_ZZZZZZ(7) = 4
      CMN_ZZZZZZ(8) = 1
      CMN_ZZZZZZ(9) = 2
      CMN_ZZZZZZ(10) = 3
      CMN_ZZZZZZ(11) = 4
      CMN_ZZZZZZ(12) = 1
      CMN_ZZZZZZ(13) = 2
      CMN_ZZZZZZ(14) = 3
      CMN_ZZZZZZ(15) = 4
      CMN_ZZZZZZ(16) = 1
      CALL DSXFSZ
      WRITE (6, 900) 1
      DO 110 IDX_K = 1, 2048
         IF (CMN_DBM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DBM', IDX_K, CMN_DBM(IDX_K)
         END IF
  110 CONTINUE
      DO 111 IDX_K = 1, 2048
         IF (CMN_DSDEVC(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSDEVC', IDX_K, CMN_DSDEVC(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (CMN_DSIO(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSIO', IDX_K, CMN_DSIO(IDX_K)
         END IF
  112 CONTINUE
      DO 113 IDX_K = 1, 2048
         IF (CMN_DSNAME(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSNAME', IDX_K, CMN_DSNAME(IDX_K)
         END IF
  113 CONTINUE
      DO 114 IDX_K = 1, 2048
         IF (CMN_FCB(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'FCB', IDX_K, CMN_FCB(IDX_K)
         END IF
  114 CONTINUE
      DO 115 IDX_K = 1, 2048
         IF (CMN_GINOX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'GINOX', IDX_K, CMN_GINOX(IDX_K)
         END IF
  115 CONTINUE
      DO 116 IDX_K = 1, 2048
         IF (CMN_XFIAT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XFIAT', IDX_K, CMN_XFIAT(IDX_K)
         END IF
  116 CONTINUE
      DO 117 IDX_K = 1, 2048
         IF (CMN_XFIST(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XFIST', IDX_K, CMN_XFIST(IDX_K)
         END IF
  117 CONTINUE
      DO 118 IDX_K = 1, 2048
         IF (CMN_ZZZZZZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZZZZZZ', IDX_K, CMN_ZZZZZZ(IDX_K)
         END IF
  118 CONTINUE
C     ---- CASE 2 ----
      DO 119 IDX_K = 1, 2048
         CMN_DBM(IDX_K) = 0
  119 CONTINUE
      CMN_DBM(1) = 1
      CMN_DBM(2) = 2
      CMN_DBM(3) = 3
      CMN_DBM(4) = 4
      CMN_DBM(5) = 1
      CMN_DBM(6) = 2
      CMN_DBM(7) = 3
      CMN_DBM(8) = 4
      CMN_DBM(9) = 1
      CMN_DBM(10) = 2
      CMN_DBM(11) = 3
      CMN_DBM(12) = 4
      CMN_DBM(13) = 1
      CMN_DBM(14) = 2
      CMN_DBM(15) = 3
      CMN_DBM(16) = 4
      DO 120 IDX_K = 1, 2048
         CMN_DSDEVC(IDX_K) = 0
  120 CONTINUE
      CMN_DSDEVC(1) = 1
      CMN_DSDEVC(2) = 2
      CMN_DSDEVC(3) = 3
      CMN_DSDEVC(4) = 4
      CMN_DSDEVC(5) = 1
      CMN_DSDEVC(6) = 2
      CMN_DSDEVC(7) = 3
      CMN_DSDEVC(8) = 4
      CMN_DSDEVC(9) = 1
      CMN_DSDEVC(10) = 2
      CMN_DSDEVC(11) = 3
      CMN_DSDEVC(12) = 4
      CMN_DSDEVC(13) = 1
      CMN_DSDEVC(14) = 2
      CMN_DSDEVC(15) = 3
      CMN_DSDEVC(16) = 4
      DO 121 IDX_K = 1, 2048
         CMN_DSIO(IDX_K) = 0
  121 CONTINUE
      CMN_DSIO(1) = 1
      CMN_DSIO(2) = 2
      CMN_DSIO(3) = 3
      CMN_DSIO(4) = 4
      CMN_DSIO(5) = 1
      CMN_DSIO(6) = 2
      CMN_DSIO(7) = 3
      CMN_DSIO(8) = 4
      CMN_DSIO(9) = 1
      CMN_DSIO(10) = 2
      CMN_DSIO(11) = 3
      CMN_DSIO(12) = 4
      CMN_DSIO(13) = 1
      CMN_DSIO(14) = 2
      CMN_DSIO(15) = 3
      CMN_DSIO(16) = 4
      DO 122 IDX_K = 1, 2048
         CMN_DSNAME(IDX_K) = 0
  122 CONTINUE
      CMN_DSNAME(1) = 1
      CMN_DSNAME(2) = 2
      CMN_DSNAME(3) = 3
      CMN_DSNAME(4) = 4
      CMN_DSNAME(5) = 1
      CMN_DSNAME(6) = 2
      CMN_DSNAME(7) = 3
      CMN_DSNAME(8) = 4
      CMN_DSNAME(9) = 1
      CMN_DSNAME(10) = 2
      CMN_DSNAME(11) = 3
      CMN_DSNAME(12) = 4
      CMN_DSNAME(13) = 1
      CMN_DSNAME(14) = 2
      CMN_DSNAME(15) = 3
      CMN_DSNAME(16) = 4
      DO 123 IDX_K = 1, 2048
         CMN_FCB(IDX_K) = 0
  123 CONTINUE
      CMN_FCB(1) = 1
      CMN_FCB(2) = 2
      CMN_FCB(3) = 3
      CMN_FCB(4) = 4
      CMN_FCB(5) = 1
      CMN_FCB(6) = 2
      CMN_FCB(7) = 3
      CMN_FCB(8) = 4
      CMN_FCB(9) = 1
      CMN_FCB(10) = 2
      CMN_FCB(11) = 3
      CMN_FCB(12) = 4
      CMN_FCB(13) = 1
      CMN_FCB(14) = 2
      CMN_FCB(15) = 3
      CMN_FCB(16) = 4
      DO 124 IDX_K = 1, 2048
         CMN_GINOX(IDX_K) = 0
  124 CONTINUE
      CMN_GINOX(1) = 1
      CMN_GINOX(2) = 2
      CMN_GINOX(3) = 3
      CMN_GINOX(4) = 4
      CMN_GINOX(5) = 1
      CMN_GINOX(6) = 2
      CMN_GINOX(7) = 3
      CMN_GINOX(8) = 4
      CMN_GINOX(9) = 1
      CMN_GINOX(10) = 2
      CMN_GINOX(11) = 3
      CMN_GINOX(12) = 4
      CMN_GINOX(13) = 1
      CMN_GINOX(14) = 2
      CMN_GINOX(15) = 3
      CMN_GINOX(16) = 4
      DO 125 IDX_K = 1, 2048
         CMN_XFIAT(IDX_K) = 0
  125 CONTINUE
      CMN_XFIAT(7) = 1128354629
      CMN_XFIAT(8) = 538976288
      DO 126 IDX_K = 1, 2048
         CMN_XFIST(IDX_K) = 0
  126 CONTINUE
      CMN_XFIST(2) = 3
      CMN_XFIST(3) = 1
      CMN_XFIST(4) = 5
      CMN_XFIST(5) = 0
      CMN_XFIST(6) = 0
      CMN_XFIST(7) = -2
      CMN_XFIST(8) = -3
      DO 127 IDX_K = 1, 2048
         CMN_ZZZZZZ(IDX_K) = 0
  127 CONTINUE
      CMN_ZZZZZZ(1) = 1
      CMN_ZZZZZZ(2) = 2
      CMN_ZZZZZZ(3) = 3
      CMN_ZZZZZZ(4) = 4
      CMN_ZZZZZZ(5) = 1
      CMN_ZZZZZZ(6) = 2
      CMN_ZZZZZZ(7) = 3
      CMN_ZZZZZZ(8) = 4
      CMN_ZZZZZZ(9) = 1
      CMN_ZZZZZZ(10) = 2
      CMN_ZZZZZZ(11) = 3
      CMN_ZZZZZZ(12) = 4
      CMN_ZZZZZZ(13) = 1
      CMN_ZZZZZZ(14) = 2
      CMN_ZZZZZZ(15) = 3
      CMN_ZZZZZZ(16) = 4
      CALL DSXFSZ
      WRITE (6, 900) 2
      DO 128 IDX_K = 1, 2048
         IF (CMN_DBM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DBM', IDX_K, CMN_DBM(IDX_K)
         END IF
  128 CONTINUE
      DO 129 IDX_K = 1, 2048
         IF (CMN_DSDEVC(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSDEVC', IDX_K, CMN_DSDEVC(IDX_K)
         END IF
  129 CONTINUE
      DO 130 IDX_K = 1, 2048
         IF (CMN_DSIO(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSIO', IDX_K, CMN_DSIO(IDX_K)
         END IF
  130 CONTINUE
      DO 131 IDX_K = 1, 2048
         IF (CMN_DSNAME(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSNAME', IDX_K, CMN_DSNAME(IDX_K)
         END IF
  131 CONTINUE
      DO 132 IDX_K = 1, 2048
         IF (CMN_FCB(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'FCB', IDX_K, CMN_FCB(IDX_K)
         END IF
  132 CONTINUE
      DO 133 IDX_K = 1, 2048
         IF (CMN_GINOX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'GINOX', IDX_K, CMN_GINOX(IDX_K)
         END IF
  133 CONTINUE
      DO 134 IDX_K = 1, 2048
         IF (CMN_XFIAT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XFIAT', IDX_K, CMN_XFIAT(IDX_K)
         END IF
  134 CONTINUE
      DO 135 IDX_K = 1, 2048
         IF (CMN_XFIST(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XFIST', IDX_K, CMN_XFIST(IDX_K)
         END IF
  135 CONTINUE
      DO 136 IDX_K = 1, 2048
         IF (CMN_ZZZZZZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZZZZZZ', IDX_K, CMN_ZZZZZZ(IDX_K)
         END IF
  136 CONTINUE
C     ---- CASE 3 ----
      DO 137 IDX_K = 1, 2048
         CMN_DBM(IDX_K) = 0
  137 CONTINUE
      CMN_DBM(1) = 4
      CMN_DBM(2) = 1
      CMN_DBM(3) = 2
      CMN_DBM(4) = 3
      CMN_DBM(5) = 4
      CMN_DBM(6) = 1
      CMN_DBM(7) = 2
      CMN_DBM(8) = 3
      CMN_DBM(9) = 4
      CMN_DBM(10) = 1
      CMN_DBM(11) = 2
      CMN_DBM(12) = 3
      CMN_DBM(13) = 4
      CMN_DBM(14) = 1
      CMN_DBM(15) = 2
      CMN_DBM(16) = 3
      DO 138 IDX_K = 1, 2048
         CMN_DSDEVC(IDX_K) = 0
  138 CONTINUE
      CMN_DSDEVC(1) = 4
      CMN_DSDEVC(2) = 1
      CMN_DSDEVC(3) = 2
      CMN_DSDEVC(4) = 3
      CMN_DSDEVC(5) = 4
      CMN_DSDEVC(6) = 1
      CMN_DSDEVC(7) = 2
      CMN_DSDEVC(8) = 3
      CMN_DSDEVC(9) = 4
      CMN_DSDEVC(10) = 1
      CMN_DSDEVC(11) = 2
      CMN_DSDEVC(12) = 3
      CMN_DSDEVC(13) = 4
      CMN_DSDEVC(14) = 1
      CMN_DSDEVC(15) = 2
      CMN_DSDEVC(16) = 3
      DO 139 IDX_K = 1, 2048
         CMN_DSIO(IDX_K) = 0
  139 CONTINUE
      CMN_DSIO(1) = 4
      CMN_DSIO(2) = 1
      CMN_DSIO(3) = 2
      CMN_DSIO(4) = 3
      CMN_DSIO(5) = 4
      CMN_DSIO(6) = 1
      CMN_DSIO(7) = 2
      CMN_DSIO(8) = 3
      CMN_DSIO(9) = 4
      CMN_DSIO(10) = 1
      CMN_DSIO(11) = 2
      CMN_DSIO(12) = 3
      CMN_DSIO(13) = 4
      CMN_DSIO(14) = 1
      CMN_DSIO(15) = 2
      CMN_DSIO(16) = 3
      DO 140 IDX_K = 1, 2048
         CMN_DSNAME(IDX_K) = 0
  140 CONTINUE
      CMN_DSNAME(1) = 4
      CMN_DSNAME(2) = 1
      CMN_DSNAME(3) = 2
      CMN_DSNAME(4) = 3
      CMN_DSNAME(5) = 4
      CMN_DSNAME(6) = 1
      CMN_DSNAME(7) = 2
      CMN_DSNAME(8) = 3
      CMN_DSNAME(9) = 4
      CMN_DSNAME(10) = 1
      CMN_DSNAME(11) = 2
      CMN_DSNAME(12) = 3
      CMN_DSNAME(13) = 4
      CMN_DSNAME(14) = 1
      CMN_DSNAME(15) = 2
      CMN_DSNAME(16) = 3
      DO 141 IDX_K = 1, 2048
         CMN_FCB(IDX_K) = 0
  141 CONTINUE
      CMN_FCB(1) = 4
      CMN_FCB(2) = 1
      CMN_FCB(3) = 2
      CMN_FCB(4) = 3
      CMN_FCB(5) = 4
      CMN_FCB(6) = 1
      CMN_FCB(7) = 2
      CMN_FCB(8) = 3
      CMN_FCB(9) = 4
      CMN_FCB(10) = 1
      CMN_FCB(11) = 2
      CMN_FCB(12) = 3
      CMN_FCB(13) = 4
      CMN_FCB(14) = 1
      CMN_FCB(15) = 2
      CMN_FCB(16) = 3
      DO 142 IDX_K = 1, 2048
         CMN_GINOX(IDX_K) = 0
  142 CONTINUE
      CMN_GINOX(1) = 4
      CMN_GINOX(2) = 1
      CMN_GINOX(3) = 2
      CMN_GINOX(4) = 3
      CMN_GINOX(5) = 4
      CMN_GINOX(6) = 1
      CMN_GINOX(7) = 2
      CMN_GINOX(8) = 3
      CMN_GINOX(9) = 4
      CMN_GINOX(10) = 1
      CMN_GINOX(11) = 2
      CMN_GINOX(12) = 3
      CMN_GINOX(13) = 4
      CMN_GINOX(14) = 1
      CMN_GINOX(15) = 2
      CMN_GINOX(16) = 3
      DO 143 IDX_K = 1, 2048
         CMN_XFIAT(IDX_K) = 0
  143 CONTINUE
      CMN_XFIAT(7) = 1128354629
      CMN_XFIAT(8) = 538976288
      DO 144 IDX_K = 1, 2048
         CMN_XFIST(IDX_K) = 0
  144 CONTINUE
      CMN_XFIST(2) = 3
      CMN_XFIST(3) = 1
      CMN_XFIST(4) = 5
      CMN_XFIST(5) = 0
      CMN_XFIST(6) = 0
      CMN_XFIST(7) = -2
      CMN_XFIST(8) = -3
      DO 145 IDX_K = 1, 2048
         CMN_ZZZZZZ(IDX_K) = 0
  145 CONTINUE
      CMN_ZZZZZZ(1) = 4
      CMN_ZZZZZZ(2) = 1
      CMN_ZZZZZZ(3) = 2
      CMN_ZZZZZZ(4) = 3
      CMN_ZZZZZZ(5) = 4
      CMN_ZZZZZZ(6) = 1
      CMN_ZZZZZZ(7) = 2
      CMN_ZZZZZZ(8) = 3
      CMN_ZZZZZZ(9) = 4
      CMN_ZZZZZZ(10) = 1
      CMN_ZZZZZZ(11) = 2
      CMN_ZZZZZZ(12) = 3
      CMN_ZZZZZZ(13) = 4
      CMN_ZZZZZZ(14) = 1
      CMN_ZZZZZZ(15) = 2
      CMN_ZZZZZZ(16) = 3
      CALL DSXFSZ
      WRITE (6, 900) 3
      DO 146 IDX_K = 1, 2048
         IF (CMN_DBM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DBM', IDX_K, CMN_DBM(IDX_K)
         END IF
  146 CONTINUE
      DO 147 IDX_K = 1, 2048
         IF (CMN_DSDEVC(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSDEVC', IDX_K, CMN_DSDEVC(IDX_K)
         END IF
  147 CONTINUE
      DO 148 IDX_K = 1, 2048
         IF (CMN_DSIO(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSIO', IDX_K, CMN_DSIO(IDX_K)
         END IF
  148 CONTINUE
      DO 149 IDX_K = 1, 2048
         IF (CMN_DSNAME(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSNAME', IDX_K, CMN_DSNAME(IDX_K)
         END IF
  149 CONTINUE
      DO 150 IDX_K = 1, 2048
         IF (CMN_FCB(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'FCB', IDX_K, CMN_FCB(IDX_K)
         END IF
  150 CONTINUE
      DO 151 IDX_K = 1, 2048
         IF (CMN_GINOX(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'GINOX', IDX_K, CMN_GINOX(IDX_K)
         END IF
  151 CONTINUE
      DO 152 IDX_K = 1, 2048
         IF (CMN_XFIAT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XFIAT', IDX_K, CMN_XFIAT(IDX_K)
         END IF
  152 CONTINUE
      DO 153 IDX_K = 1, 2048
         IF (CMN_XFIST(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XFIST', IDX_K, CMN_XFIST(IDX_K)
         END IF
  153 CONTINUE
      DO 154 IDX_K = 1, 2048
         IF (CMN_ZZZZZZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZZZZZZ', IDX_K, CMN_ZZZZZZ(IDX_K)
         END IF
  154 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
