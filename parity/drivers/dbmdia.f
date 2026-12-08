      PROGRAM DBMDDR
C     Auto-generated bit-exact parity driver for DBMDIA (Rusty Etch).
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
      INTEGER CMN_SYSTEM(2048)
      COMMON /SYSTEM/ CMN_SYSTEM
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
         CMN_SYSTEM(IDX_K) = 0
  106 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 30030011
      CMN_SYSTEM(47) = 40060022
      CMN_SYSTEM(48) = 50090030
      CMN_SYSTEM(49) = 20120041
      CMN_SYSTEM(50) = 30150002
      CMN_SYSTEM(51) = 40180010
      CMN_SYSTEM(52) = 50210021
      CMN_SYSTEM(53) = 20240032
      CMN_SYSTEM(54) = 30270040
      DO 107 IDX_K = 1, 2048
         CMN_ZZZZZZ(IDX_K) = 0
  107 CONTINUE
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
      CALL DBMDIA
      WRITE (6, 900) 1
      DO 108 IDX_K = 1, 2048
         IF (CMN_DBM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DBM', IDX_K, CMN_DBM(IDX_K)
         END IF
  108 CONTINUE
      DO 109 IDX_K = 1, 2048
         IF (CMN_DSDEVC(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSDEVC', IDX_K, CMN_DSDEVC(IDX_K)
         END IF
  109 CONTINUE
      DO 110 IDX_K = 1, 2048
         IF (CMN_DSIO(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSIO', IDX_K, CMN_DSIO(IDX_K)
         END IF
  110 CONTINUE
      DO 111 IDX_K = 1, 2048
         IF (CMN_DSNAME(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSNAME', IDX_K, CMN_DSNAME(IDX_K)
         END IF
  111 CONTINUE
      DO 112 IDX_K = 1, 2048
         IF (CMN_FCB(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'FCB', IDX_K, CMN_FCB(IDX_K)
         END IF
  112 CONTINUE
      DO 113 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  113 CONTINUE
      DO 114 IDX_K = 1, 2048
         IF (CMN_ZZZZZZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZZZZZZ', IDX_K, CMN_ZZZZZZ(IDX_K)
         END IF
  114 CONTINUE
C     ---- CASE 2 ----
      DO 115 IDX_K = 1, 2048
         CMN_DBM(IDX_K) = 0
  115 CONTINUE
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
      DO 116 IDX_K = 1, 2048
         CMN_DSDEVC(IDX_K) = 0
  116 CONTINUE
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
      DO 117 IDX_K = 1, 2048
         CMN_DSIO(IDX_K) = 0
  117 CONTINUE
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
      DO 118 IDX_K = 1, 2048
         CMN_DSNAME(IDX_K) = 0
  118 CONTINUE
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
      DO 119 IDX_K = 1, 2048
         CMN_FCB(IDX_K) = 0
  119 CONTINUE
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
      DO 120 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  120 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 40030021
      CMN_SYSTEM(47) = 50060032
      CMN_SYSTEM(48) = 20090040
      CMN_SYSTEM(49) = 30120001
      CMN_SYSTEM(50) = 40150012
      CMN_SYSTEM(51) = 50180020
      CMN_SYSTEM(52) = 20210031
      CMN_SYSTEM(53) = 30240042
      CMN_SYSTEM(54) = 40270000
      DO 121 IDX_K = 1, 2048
         CMN_ZZZZZZ(IDX_K) = 0
  121 CONTINUE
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
      CALL DBMDIA
      WRITE (6, 900) 2
      DO 122 IDX_K = 1, 2048
         IF (CMN_DBM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DBM', IDX_K, CMN_DBM(IDX_K)
         END IF
  122 CONTINUE
      DO 123 IDX_K = 1, 2048
         IF (CMN_DSDEVC(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSDEVC', IDX_K, CMN_DSDEVC(IDX_K)
         END IF
  123 CONTINUE
      DO 124 IDX_K = 1, 2048
         IF (CMN_DSIO(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSIO', IDX_K, CMN_DSIO(IDX_K)
         END IF
  124 CONTINUE
      DO 125 IDX_K = 1, 2048
         IF (CMN_DSNAME(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSNAME', IDX_K, CMN_DSNAME(IDX_K)
         END IF
  125 CONTINUE
      DO 126 IDX_K = 1, 2048
         IF (CMN_FCB(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'FCB', IDX_K, CMN_FCB(IDX_K)
         END IF
  126 CONTINUE
      DO 127 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  127 CONTINUE
      DO 128 IDX_K = 1, 2048
         IF (CMN_ZZZZZZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZZZZZZ', IDX_K, CMN_ZZZZZZ(IDX_K)
         END IF
  128 CONTINUE
C     ---- CASE 3 ----
      DO 129 IDX_K = 1, 2048
         CMN_DBM(IDX_K) = 0
  129 CONTINUE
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
      DO 130 IDX_K = 1, 2048
         CMN_DSDEVC(IDX_K) = 0
  130 CONTINUE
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
      DO 131 IDX_K = 1, 2048
         CMN_DSIO(IDX_K) = 0
  131 CONTINUE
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
      DO 132 IDX_K = 1, 2048
         CMN_DSNAME(IDX_K) = 0
  132 CONTINUE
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
      DO 133 IDX_K = 1, 2048
         CMN_FCB(IDX_K) = 0
  133 CONTINUE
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
      DO 134 IDX_K = 1, 2048
         CMN_SYSTEM(IDX_K) = 0
  134 CONTINUE
      CMN_SYSTEM(2) = 6
      CMN_SYSTEM(46) = 50030031
      CMN_SYSTEM(47) = 20060042
      CMN_SYSTEM(48) = 30090000
      CMN_SYSTEM(49) = 40120011
      CMN_SYSTEM(50) = 50150022
      CMN_SYSTEM(51) = 20180030
      CMN_SYSTEM(52) = 30210041
      CMN_SYSTEM(53) = 40240002
      CMN_SYSTEM(54) = 50270010
      DO 135 IDX_K = 1, 2048
         CMN_ZZZZZZ(IDX_K) = 0
  135 CONTINUE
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
      CALL DBMDIA
      WRITE (6, 900) 3
      DO 136 IDX_K = 1, 2048
         IF (CMN_DBM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DBM', IDX_K, CMN_DBM(IDX_K)
         END IF
  136 CONTINUE
      DO 137 IDX_K = 1, 2048
         IF (CMN_DSDEVC(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSDEVC', IDX_K, CMN_DSDEVC(IDX_K)
         END IF
  137 CONTINUE
      DO 138 IDX_K = 1, 2048
         IF (CMN_DSIO(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSIO', IDX_K, CMN_DSIO(IDX_K)
         END IF
  138 CONTINUE
      DO 139 IDX_K = 1, 2048
         IF (CMN_DSNAME(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'DSNAME', IDX_K, CMN_DSNAME(IDX_K)
         END IF
  139 CONTINUE
      DO 140 IDX_K = 1, 2048
         IF (CMN_FCB(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'FCB', IDX_K, CMN_FCB(IDX_K)
         END IF
  140 CONTINUE
      DO 141 IDX_K = 1, 2048
         IF (CMN_SYSTEM(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'SYSTEM', IDX_K, CMN_SYSTEM(IDX_K)
         END IF
  141 CONTINUE
      DO 142 IDX_K = 1, 2048
         IF (CMN_ZZZZZZ(IDX_K) .NE. 0) THEN
            WRITE (6, 908) 'ZZZZZZ', IDX_K, CMN_ZZZZZZ(IDX_K)
         END IF
  142 CONTINUE
      STOP
  900 FORMAT ('CASE ', I2)
  901 FORMAT ('  ', A6, '(', I4, ')=', L1)
  905 FORMAT ('  ', A6, '(', I4, ')=[', A, ']')
  908 FORMAT ('  ', A6, '(', I4, ')=', Z8.8)
  916 FORMAT ('  ', A6, '(', I4, ')=', Z16.16)
  928 FORMAT ('  ', A6, '(', I4, ')=', Z8.8, ',', Z8.8)
  936 FORMAT ('  ', A6, '(', I4, ')=', Z16.16, ',', Z16.16)
      END
