      PROGRAM DBMNDR
C     Auto-generated bit-exact parity driver for DBMNAM (Rusty Etch).
      INTEGER CMN_XFIAT(2048)
      COMMON /XFIAT/ CMN_XFIAT
      INTEGER CMN_XFIST(2048)
      COMMON /XFIST/ CMN_XFIST
      INTEGER A_IGNAME
      INTEGER A_NAME(2)
      INTEGER A_IFILEX
      INTEGER IDX_K
C     ---- CASE 1 ----
      DO 101 IDX_K = 1, 2048
         CMN_XFIAT(IDX_K) = 0
  101 CONTINUE
      CMN_XFIAT(7) = 1128354629
      CMN_XFIAT(8) = 538976288
      DO 102 IDX_K = 1, 2048
         CMN_XFIST(IDX_K) = 0
  102 CONTINUE
      CMN_XFIST(2) = 3
      CMN_XFIST(3) = 1
      CMN_XFIST(4) = 5
      CMN_XFIST(5) = 0
      CMN_XFIST(6) = 0
      CMN_XFIST(7) = -2
      CMN_XFIST(8) = -3
      A_IGNAME = 4
      DO 103 IDX_K = 1, 2
         A_NAME(IDX_K) = 0
  103 CONTINUE
      A_NAME(1) = -3
      A_NAME(2) = -1
      A_IFILEX = 5
      CALL DBMNAM(A_IGNAME, A_NAME, A_IFILEX)
      WRITE (6, 900) 1
      WRITE (6, 908) 'NAME', 1, A_NAME(1)
      WRITE (6, 908) 'NAME', 2, A_NAME(2)
      DO 104 IDX_K = 1, 2048
         IF (CMN_XFIAT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XFIAT', IDX_K, CMN_XFIAT(IDX_K)
         END IF
  104 CONTINUE
      DO 105 IDX_K = 1, 2048
         IF (CMN_XFIST(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XFIST', IDX_K, CMN_XFIST(IDX_K)
         END IF
  105 CONTINUE
C     ---- CASE 2 ----
      DO 106 IDX_K = 1, 2048
         CMN_XFIAT(IDX_K) = 0
  106 CONTINUE
      CMN_XFIAT(7) = 1128354629
      CMN_XFIAT(8) = 538976288
      DO 107 IDX_K = 1, 2048
         CMN_XFIST(IDX_K) = 0
  107 CONTINUE
      CMN_XFIST(2) = 3
      CMN_XFIST(3) = 1
      CMN_XFIST(4) = 5
      CMN_XFIST(5) = 0
      CMN_XFIST(6) = 0
      CMN_XFIST(7) = -2
      CMN_XFIST(8) = -3
      A_IGNAME = 0
      DO 108 IDX_K = 1, 2
         A_NAME(IDX_K) = 0
  108 CONTINUE
      A_NAME(1) = 9
      A_NAME(2) = 18
      A_IFILEX = 0
      CALL DBMNAM(A_IGNAME, A_NAME, A_IFILEX)
      WRITE (6, 900) 2
      WRITE (6, 908) 'NAME', 1, A_NAME(1)
      WRITE (6, 908) 'NAME', 2, A_NAME(2)
      DO 109 IDX_K = 1, 2048
         IF (CMN_XFIAT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XFIAT', IDX_K, CMN_XFIAT(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (CMN_XFIST(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XFIST', IDX_K, CMN_XFIST(IDX_K)
         END IF
  110 CONTINUE
C     ---- CASE 3 ----
      DO 111 IDX_K = 1, 2048
         CMN_XFIAT(IDX_K) = 0
  111 CONTINUE
      CMN_XFIAT(7) = 1128354629
      CMN_XFIAT(8) = 538976288
      DO 112 IDX_K = 1, 2048
         CMN_XFIST(IDX_K) = 0
  112 CONTINUE
      CMN_XFIST(2) = 3
      CMN_XFIST(3) = 1
      CMN_XFIST(4) = 5
      CMN_XFIST(5) = 0
      CMN_XFIST(6) = 0
      CMN_XFIST(7) = -2
      CMN_XFIST(8) = -3
      A_IGNAME = -2
      DO 113 IDX_K = 1, 2
         A_NAME(IDX_K) = 0
  113 CONTINUE
      A_NAME(1) = -7
      A_NAME(2) = -9
      A_IFILEX = -4
      CALL DBMNAM(A_IGNAME, A_NAME, A_IFILEX)
      WRITE (6, 900) 3
      WRITE (6, 908) 'NAME', 1, A_NAME(1)
      WRITE (6, 908) 'NAME', 2, A_NAME(2)
      DO 114 IDX_K = 1, 2048
         IF (CMN_XFIAT(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XFIAT', IDX_K, CMN_XFIAT(IDX_K)
         END IF
  114 CONTINUE
      DO 115 IDX_K = 1, 2048
         IF (CMN_XFIST(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'XFIST', IDX_K, CMN_XFIST(IDX_K)
         END IF
  115 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
      END
